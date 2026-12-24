"""Replay the free diffusion measurements from rank-local step records."""
from collections import defaultdict
import csv
from itertools import product
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent
if not (here / "steps.tsv").exists():
    here = here / "free"
if not __debug__:
    raise SystemExit("enable assertions")


def table(name):
    with (here / (name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return (row.get("case", row.get("series")), *(int(row[k]) for k in ("ranks", "threads", "repeat", "rank")))


steps, profiles = defaultdict(list), defaultdict(dict)
for row in table("steps"):
    steps[key(row)].append(row)
for row in table("collectives"):
    calls = profiles[key(row)]
    assert row["family"] not in calls and int(row["elapsed_ns"]) >= 0
    calls[row["family"]] = int(row["calls"])
samples = {key(r): r for r in table("timings")}
assert samples.keys() == profiles.keys() == steps.keys() and len(samples) == 84
for k, timing in samples.items():
    assert profiles[k] == dict(scatter=2, gather=0, alltoall=84, allgather=5, broadcast=0)
    assert [int(s["step"]) for s in steps[k]] == list(range(1,21))
    for field in ("bytes", "messages", "rounds", "step_ns", "communication_ns", "particles"):
        name = "after" if field == "particles" else field
        assert sum(int(s[name]) for s in steps[k]) == int(timing[field])
    assert all(s["flags"] == s["partition_ns"] == "0" and s["rounds"] == "2" for s in steps[k])

digests = {}
reference = {}
print("series\tranks\tthreads\tN\tmedian_ms\tmin_ms\tmax_ms\tspeedup\tefficiency\tcommunication_pct\tmean_bytes\tpeak_load_ratio")
for series, n, workers in product(("strong","weak"), (1,2,4), (1,2)):
    count = 8192 if series == "strong" else n*4096
    elapsed = []
    peak = 0
    records = []
    hosts = (here / f"placement-{n}-{workers}.txt").read_text().split()
    assert len(hosts) == n and len(set(hosts)) == (2 if n == 4 else 1)
    for rep in (1,2,3):
        ranks = [(series,n,workers,rep,r) for r in range(n)]
        run = [samples[idx] for idx in ranks]
        assert [r["host"] for r in run] == hosts
        for r in run:
            assert digests.setdefault(count,r["sha256"]) == r["sha256"]
        for i in range(20):
            loads = [int(steps[k][i]["after"]) for k in ranks]
            assert sum(loads) == count
            peak = max(peak,n*max(loads)/count)
        elapsed.append(max(int(r["step_ns"]) for r in run)/1e6)
        records.extend(run)
    duration = median(elapsed)
    ratio = reference.setdefault((series,workers),duration)/duration
    efficiency = ratio/n if series == "strong" else ratio
    fraction = 100*sum(int(r["communication_ns"]) for r in records)/sum(int(r["step_ns"]) for r in records)
    average = sum(int(r["bytes"]) for r in records)/len(records)
    fields = [duration,min(elapsed),max(elapsed),ratio,efficiency,fraction,average,peak]
    print(series,n,workers,count,*(f"{x:.6f}" for x in fields),sep="\t")
