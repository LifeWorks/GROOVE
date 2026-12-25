"""A fixed A/B parent acquires C and its first soluble population rules."""
from domain_assembly_turnover_rates import base

prefix = ("prior", "introduce")
parents = (
    ("fixed", "1x1x1", 1, 0, None),
    ("parallel", "2x1x2", 1, 0, None),
    ("prior", "1x2x1", 2, 1, "parallel"),
)


def split(folder, bound):
    path = folder/"model.inp"
    header, rules = path.read_text().split("start reactions")
    c = next(line for line in header.splitlines() if "C : 1" in line)
    header = header.replace(c+"\n", "")
    first = rules.index("    C(c1) + A(a1)")
    second = rules.index("    A(a1) + B(b2)")
    ac = rules[first:second]
    ab, _, other = rules[second:].partition("    observeLabel = bound\n")
    assert ac.count("<->") == ab.count("<->") == 1 and "0 ->" in other
    if not bound:
        ab = ab.replace("onRate3Dka = 1e7", "onRate3Dka = 0")
    path.write_text(header+"start reactions\n"+ab+"    observeLabel = bound\nend reactions\n")
    (folder/"prior.inp").write_text(
        "start reactions\n"+ab.splitlines()[0]+"\n    onRate3Dka = 100\n    offRatekb = 1e6\nend reactions\n")
    (folder/"introduce.inp").write_text(
        "start molecules\n"+c+"\nend molecules\nstart reactions\n"+ac+other)
    coords = folder/"coords"
    lines = coords.read_text().splitlines()
    assert len(lines) == 3 and " C " in lines[-1]
    coords.write_text("\n".join(lines[:2])+"\n")


def parent_runs(folder, bound, table):
    first = None
    writers = {}
    for tag, grid, workers, t, parent in parents:
        dest, ranks = base.run(folder, t, 1, tag, grid, workers, parent, prefix[:t])
        meta = (dest/"restart-1/manifest").read_text().splitlines()[0].split()
        version = 3 if t else 1
        assert meta[0] == f"NRAM{version}" and len(meta) == 6+t
        writer, step, seed, allocated, n = map(int,meta[1:6])
        assert (step, seed, allocated, n) == (1, 123, 2, ranks)
        assert writers.setdefault(t,writer) == writer and len(set(writers.values())) == len(writers)
        merged = base.validate(dest, ranks, t, 1, "", {s:[0,1] for s in range(t,2)})
        ends = [line for line in merged["domains"] if line.startswith("1\t")]
        assert len(ends) == 2
        linked = [site.split(",")[-2] for line in ends for site in line.split("\t")[-1].split("|")]
        assert sorted(v for v in linked if v != "-") == (["0","1"] if bound else [])
        if tag == "fixed":
            first, poses = merged, ends
        elif t:
            assert ends == poses and not merged["changes"]
        else:
            assert merged == first
        table.writerow([folder.name, tag, ranks, workers, t, 1, version, writer, int(bound),
                        *(base.digest(merged[k]) for k in base.outputs)])
    return poses


def verify_placement(merged, poses):
    rows = [row for row in merged["domains"] if row.startswith("1\t")]
    assert len(rows) == 3 and rows[:2] == poses
    assert rows[2].split("\t")[1:3] == ["2","2"]
