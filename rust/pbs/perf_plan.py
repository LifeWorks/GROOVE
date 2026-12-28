"""One finite comparison, split by workload. Each tuple is an entire simulation."""

FIXED = {"A": (65536, 6000), "B": (2000, 4000), "C": (300, 12000), "D": (32768, 480)}


def layouts(part, transport="ob1", implementation="ompi4", hosts=4):
    if part == "joint":
        # Run the scaling and worker selections on the same nodes. Their
        # one-host pure 32-rank controls are shared.
        groups = (layouts(name, transport, implementation, hosts) for name in ("scale", "hybrids"))
        return list(dict.fromkeys(row for group in groups for row in group))
    rows = []

    def add(case, name, engine, path="local", nodes=1, ranks=1, workers=1, size=None):
        count, steps = FIXED[case]
        rows.append((case, size or count, steps, name, engine, path, nodes, ranks, workers))

    if part in ("A", "B", "C"):
        if part != "A":
            add(part, "v031", "cpp")
        for name in ("v031", "new"):
            add(part, name, "serial")
            if part != "C":
                add(part, name, "rayon", workers=8)
        if part != "C":
            for version in ("4", "5"):
                for name, adapter in (("v031", "ompi"), ("new", "ompi"), ("new", "rsmpi")):
                    add(part, name, adapter+version, "ob1", 2, 8)
                    if part == "A":
                        add(part, name, adapter+version, "ob1", 2, 4, 2)
    elif part == "fabric":
        for path in ("ob1", "ucx"):
            for version in ("4", "5"):
                for name, adapter in (("v031", "ompi"), ("new", "ompi"), ("new", "rsmpi")):
                    add("D", name, adapter+version, path, 2, 8)
        add("D", "new", "mpich", "ofi", 2, 8)
    elif part in ("scale", "hybrids"):
        assert implementation in ("ompi4", "ompi5") and transport in ("ob1", "ucx")
        portable = implementation.replace("ompi", "rsmpi")
        if part == "scale":
            assert hosts in (2, 4)
            for n in (1, 2, 4, 8, 16, 32, 64, 128):
                nodes = max(1, n//32)
                if nodes > hosts:
                    break
                add("D", "new", implementation, transport, nodes, n)
                if n in (1, 8, 32, 64, 128):
                    add("D", "new", portable, transport, nodes, n)
                if n in (1, 32, 64, 128):
                    add("D", "v031", implementation, transport, nodes, n)
            for nodes in (1, 2, 4):
                if nodes > hosts:
                    break
                for name, backend in (("v031", implementation), ("new", implementation), ("new", portable)):
                    add("D", name, backend, transport, nodes, nodes*8, size=nodes*8192)
        else:
            # Same 32 physical CPUs in every layout on a given node count.
            for nodes in (1, 2):
                for workers in (1, 2, 4, 8):
                    for adapter in (implementation, portable):
                        add("D", "new", adapter, transport, nodes, 32//workers, workers)
                    if workers == 4:
                        add("D", "v031", implementation, transport, nodes, 32//workers, workers)
    else:
        raise ValueError(part)
    # At four hosts the final weak point and a 32-rank strong run would
    # coincide if the latter were split over four hosts. Never repeat a row.
    assert len(set(rows)) == len(rows)
    return rows


def schedule(rows):
    # Warm up once, reverse and rotate paired controls between timed passes.
    assert rows
    for rep in range(4):
        ordered = rows[::-1] if rep % 2 else rows[:]
        split = len(rows)//2 if rep >= 2 else 0
        for row in ordered[split:]+ordered[:split]:
            yield (*row, rep)
