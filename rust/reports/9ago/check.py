"""Regenerate medians and matched ratios from the immutable per-launch records."""
from collections import defaultdict
import csv
from pathlib import Path
from statistics import median
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "9agn"))
from check import ident, table, verify

job = "377122"


def rows(name):
    return table(here / f"{job}.{name}.tsv")


def emit(name, columns, records):
    lines = ["\t".join(columns.split())]
    for record in records:
        assert len(record) == len(columns.split())
        lines.append("\t".join(f"{v:.6f}" if isinstance(v, float) else str(v) for v in record))
    path = here / (name + ".tsv")
    data = "\n".join(lines) + "\n"
    if sys.argv[1:] == ["--write"]:
        path.write_text(data)
    else:
        assert path.read_text() == data, path


def configs():
    yield "serial", 1, 1, 1
    for n in (1, 2, 4, 8):
        yield "rayon", 1, 1, n
    for hosts in (1, 2):
        for engine in ("ompi4", "ompi5"):
            yield engine, hosts, 4, 2
            for n in (1, 2, 4, 8):
                if n >= hosts:
                    yield engine, hosts, n, 1
        for n in (4, 8):
            yield "mpich", hosts, n, 1


def main():
    assert __debug__
    [receipt] = table(here / "receipts.tsv")
    assert receipt["job"] == job and receipt["exit"] == "0"
    seen = verify(here, job)
    cases = ["binding", "resident"]
    assert seen == {(m, b, str(h), str(n), str(t), str(rep))
                    for m in cases for b, h, n, t in configs() for rep in range(4)}
    times = {ident(r): r for r in rows("timings")}
    groups = defaultdict(list)
    for row in rows("runs"):
        key = ident(row)
        if row["rep"] == "0":
            continue
        t = times[key]
        groups[key[:-1]].append((int(row["elapsed_ns"]), int(t["startup_ns"]),
                                 int(t["max_init_ns"]), int(t["max_solve_ns"]),
                                 int(row["slowest_rank_collectives_ns"])))
    metrics = {}
    raw = {ident({**r, "rep": "0"})[:-1]: r for r in rows("summary")}
    assert len(raw) == len(groups) == 54
    for k, group in groups.items():
        assert len(group) == 3
        total, start, init, solve, comm = map(median, zip(*group))
        low, mid, high = sorted(r[0] for r in group)
        assert mid == total
        assert (low, mid, high, comm) == tuple(int(raw[k][v]) for v in
                  ["min_ns", "median_ns", "max_ns", "median_collectives_ns"])
        metrics[k] = [x / 1e6 for x in (low, total, high, start, init, solve, comm)]

    details, pairs = [], []
    for case in cases:
        serial = metrics[case, "serial", "1", "1", "1"][1]
        for backend, nodes, ranks, threads in configs():
            h, n, t = map(str, (nodes, ranks, threads))
            v = metrics[case, backend, h, n, t]
            cpus = ranks * threads
            one = metrics.get((case, backend, "1", "1", "1"))
            same = metrics[case, backend, "1", n, t]
            speed = serial / v[1]
            baseline = one[1] / v[1] if one else "-"
            eff = baseline / cpus if one else "-"
            details.append([case, backend, h, n, t, cpus, *v, speed, speed / cpus,
                            baseline, eff, same[1] / v[1] if nodes == 2 else "-"])
            if backend == "ompi5":
                old = metrics[case, "ompi4", h, n, t]
                pairs.append([case, h, n, t, old[1], v[1], 100 * (v[1] / old[1] - 1),
                              100 * (old[1] / v[1] - 1), old[3], v[3], old[5], v[5],
                              old[6], v[6], int(max(v[0], old[0]) <= min(v[2], old[2]))])
    emit("medians", "case engine nodes ranks threads cpus min_ms total_ms max_ms startup_ms init_ms "
         "solve_ms collectives_ms serial_speedup efficiency scaling_speedup scaling_efficiency two_vs_one", details)
    emit("matched", "case nodes ranks threads ompi4_ms ompi5_ms time_change_pct speed_change_pct "
         "startup4_ms startup5_ms solve4_ms solve5_ms comm4_ms comm5_ms ranges_overlap", pairs)
    print("216 launches, 54 warmups, 162 measurements, 54 medians and 18 matched comparisons passed")


if __name__ == "__main__":
    main()
