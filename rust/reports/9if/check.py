"""Verify the two-node reaction timings from archived counters only."""
from collections import defaultdict
import csv
from itertools import product
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")


def table(file):
    with (root/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return (r["series"], *(int(r[k]) for k in ("ranks", "threads", "repeat", "rank")))


def total(group, name):
    return sum(int(r[name]) for r in group)


steps = defaultdict(list)
for row in table("steps.tsv"):
    steps[key(row)].append(row)
timings = {key(r): r for r in table("timings.tsv")}
assert steps.keys() == timings.keys() and len(timings) == 84
for identity, rows in steps.items():
    r = timings[identity]
    assert [int(s["step"]) for s in rows] == list(range(1, 21))
    assert all(s["host"] == r["host"] and s["count"] == r["count"] for s in rows)
    for field in list(r)[7:-3]:
        assert total(rows, field) == int(r[field]), (identity, field)
    assert max(int(s["after"]) for s in rows) == int(r["busiest"])
    for s in rows:
        assert int(s["alltoall_calls"]) == 2*int(s["rounds"])
        assert int(s["allgather_calls"]) == 2*int(s["flags"])
        assert s["particles"] == s["before"] == s["after"]

calls = defaultdict(dict)
for row in table("collectives.tsv"):
    group = calls[key(row)]
    assert row["family"] not in group and int(row["elapsed_ns"]) >= 0
    group[row["family"]] = int(row["calls"])
assert calls.keys() == timings.keys()
for identity, group in calls.items():
    assert group == dict(scatter=2, gather=0, broadcast=0,
                         alltoall=int(timings[identity]["alltoall_calls"]) + 4,
                         allgather=int(timings[identity]["allgather_calls"]) + 5)

print("series\tranks\tthreads\tN\tmedian_ms\tmin_ms\tmax_ms\tspeedup\tefficiency"
      "\tcommunication_pct\twait_pct\tmean_bytes\tpeak_load_ratio\tassociations\treleases\tcross\tmigrated")
reference = {}
digests = {}
for kind, n, nt in product(("strong", "weak"), (1, 2, 4), (1, 2)):
    count = 2048 if kind == "strong" else 1024*n
    series = []
    times = []
    observed = set()
    for rep in (1, 2, 3):
        group = [(kind, n, nt, rep, rank) for rank in range(n)]
        rows = [timings[identity] for identity in group]
        assert len({r["host"] for r in rows}) == (2 if n == 4 else 1)
        for r in rows:
            assert int(r["count"]) == count
            pair = r["sha256"], r["events_sha256"]
            assert digests.setdefault(count, pair) == pair
        dimers = 0
        for t in range(20):
            frame = [steps[identity][t] for identity in group]
            assert total(frame, "particles") == count
            dimers += total(frame, "associations") - total(frame, "releases")
            assert total(frame, "dimers") == dimers
        observed.add(tuple(total(rows, name) for name in ("associations", "releases", "cross", "migrated_dimers")))
        series.extend(rows)
        times.append(max(int(r["step_ns"]) for r in rows)/1e6)
    assert len(observed) == 1
    med = median(times)
    ratio = reference.setdefault((kind, nt), med)/med
    strong = kind == "strong"
    rank_time = total(series, "step_ns")
    peak = max(int(r["busiest"]) for r in series)*n/count
    print(kind, n, nt, count, f"{med:.3f}", f"{min(times):.3f}", f"{max(times):.3f}",
          f"{ratio:.4f}" if strong else "-", f"{ratio/n if strong else ratio:.4f}",
          f'{100*total(series, "communication_ns")/rank_time:.3f}',
          f'{100*total(series, "wait_ns")/rank_time:.3f}', f'{total(series, "bytes")/3:.0f}',
          f"{peak:.4f}", *observed.pop(), sep="\t")
assert set(digests) == {1024, 2048, 4096}
