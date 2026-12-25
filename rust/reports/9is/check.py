"""Verify the two-node rigid-region timings from archived counters only."""
from collections import defaultdict
import csv
from hashlib import sha256
import re
import sys
from itertools import product
from pathlib import Path
from statistics import median

# #398 replaced the two initial broadcasts by a length and payload
# allgather. Retain the old contract for the published baseline.
agreement = sys.argv[-1] == "--agreement"
args = sys.argv[1:-1] if agreement else sys.argv[1:]
assert len(args) <= 1
root = Path(args[0]) if args else Path(__file__).resolve().parent/"baseline"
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
raw = table("timings.tsv")
assert len(raw) == 84
timings = {key(r): r for r in raw}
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
        assert int(s["partition_ns"]) == 0
        assert int(s["idle_routes"]) <= int(s["rounds"])
        assert int(s["step_ns"]) >= int(s["communication_ns"]) > 0
        assert all(int(v) >= 0 for name, v in s.items() if name not in ("host", "series"))

calls = defaultdict(dict)
for row in table("collectives.tsv"):
    group = calls[key(row)]
    assert row["family"] not in group and int(row["elapsed_ns"]) >= 0
    group[row["family"]] = int(row["calls"])
assert calls.keys() == timings.keys()
for identity, group in calls.items():
    assert group == dict(scatter=0, gather=0, broadcast=1 if agreement else 3,
                         alltoall=int(timings[identity]["alltoall_calls"]) + 2,
                         allgather=int(timings[identity]["allgather_calls"]) + (6 if agreement else 4)), (identity, group)

print("series\tranks\tthreads\tN\tmedian_ms\tmin_ms\tmax_ms\tspeedup\tefficiency"
      "\tcommunication_pct\twait_pct\tmean_bytes\tpeak_load_ratio\tassociations\treleases\tcross\tmigrated")
reference = {}
digests = {}
observations = set()
for kind, n, nt in product(("strong", "weak"), (1, 2, 4), (1, 2)):
    count = 1024 if kind == "strong" else 512*n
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
        bonds = 0
        trajectory = []
        for t in range(20):
            frame = [steps[identity][t] for identity in group]
            assert total(frame, "particles") == count
            bonds += total(frame, "associations") - total(frame, "releases")
            assert total(frame, "bonds") == bonds and 0 <= bonds <= count
            complexes = total(frame, "complexes")
            assert 0 < complexes <= count and complexes + bonds >= count
            assert len({s["replays"] for s in frame}) == 1
            trajectory.append((complexes, bonds, total(frame, "associations"), total(frame, "releases"),
                               total(frame, "regions"), int(frame[0]["replays"])))
        assert re.fullmatch("[0-9a-f]{64}", pair[0])
        assert sha256(repr(trajectory).encode("ascii")).hexdigest() == pair[1]
        for metric in ("associations", "releases", "cross", "migrated_linked"):
            if total(rows, metric):
                observations.add(metric)
        observed.add(tuple(total(rows, name) for name in ("associations", "releases", "cross", "migrated_linked")))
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
assert set(digests) == {512, 1024, 2048}
assert observations == {"associations", "releases", "cross", "migrated_linked"}, observations
