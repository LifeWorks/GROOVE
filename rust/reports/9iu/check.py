"""Recompute the registered load and traffic checks, optionally rerunning the saved tail."""
from collections import Counter, defaultdict
import csv
import math
from pathlib import Path
import shutil
from statistics import mean
import sys

here = Path(__file__).resolve().parent
cases = {
    "one": ("1x1x1", 1, 0),
    "fixed": ("2x2x1", 1, 0),
    "marginal": ("2x2x1", 1, 0),
    "conditional": ("2x2x1", 1, 0),
    "hybrid": ("2x2x1", 2, 0),
    "octants": ("2x2x2", 1, 0),
    "single": ("1x1x1", 1, 2),
    "same": ("2x2x1", 1, 2),
    "changed": ("1x2x1", 2, 2),
    "more": ("2x2x2", 1, 2),
}


def table(name):
    with (here / (name+".tsv")).open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            tag = row.pop("case")
            assert (row.pop("shape"), int(row.pop("threads")), int(row.pop("start"))) == cases[tag]
            yield tag, row


def review(agreement=False):
    digests = {}
    for tag, row in table("digests"):
        assert tag not in digests and len(row) == 6
        assert all(len(v) == 64 and int(v, 16) >= 0 for v in row.values())
        digests[tag] = row
    assert digests.keys() == cases.keys()
    assert len({r["cif"] for r in digests.values()}) == 1
    metrics, families = {}, {}
    for tag, row in table("traffic"):
        key = (tag, int(row.pop("step")), int(row.pop("rank")))
        assert key not in metrics
        metrics[key] = {k:int(v) for k,v in row.items()}
    for tag, row in table("calls"):
        key = (tag, int(row["rank"]), row["family"])
        assert key not in families and int(row["elapsed_ns"]) >= 0
        families[key] = int(row["calls"])
    assert len(metrics) == 450 and len(families) == 200
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    timers = ("step", "communication", "wait", "partition")
    writer.writerow(["case", "ranks", "threads", "start", "first_before", "first_after",
                     "mean_peak", "mean_peak_over_ideal", "associations", "releases",
                     "migrated_linked", *(k+"_ms" for k in timers)])
    ref = {}
    scores = {}
    for tag, (shape, threads, start) in cases.items():
        assert digests[tag] == digests["single" if start else "one"]
        axes = list(map(int,shape.split("x")))
        n = math.prod(axes)
        balance = tag not in ("one","fixed","single")
        split = sum(v > 1 for v in axes)
        levels = split if split > 1 and balance and tag != "marginal" else 0
        steps = 12-start
        rounds = steps//2 if balance else 0
        by_rank = defaultdict(Counter)
        total, cost = Counter(), Counter()
        bonds = ref[start]["bonds"] if start else 0
        peaks, before = [], []
        for step in range(start+1,13):
            samples = [metrics.pop((tag, step, rank)) for rank in range(n)]
            flow = Counter()
            for rank, data in enumerate(samples):
                assert data["after"] == data["particles"]
                assert (data["partition_ns"] > 0) == (balance and step % 2 == 0)
                flow.update(data)
                by_rank[rank].update(data)
            assert flow["before"] == flow["after"] == 512
            bonds += flow["associations"]-flow["releases"]
            assert flow["bonds"] == bonds
            if tag == "one":
                ref[step] = flow
            assert all(ref[step][k] == flow[k] for k in (
                "complexes", "bonds", "regions", "associations", "releases"))
            total.update(flow)
            if step%2 == 0:
                peaks.append(max(d["after"] for d in samples))
                before.append(max(d["before"] for d in samples))
            for k in timers:
                cost[k] += max(d[k+"_ns"] for d in samples)
        for rank, sums in by_rank.items():
            # At restart each old partition is read once and redistributed.
            expected = dict(scatter=0, gather=0, broadcast=steps+(0 if start or agreement else 2),
                            alltoall=2*sums["rounds"]+(4 if start else 2)+2*rounds*(1+levels),
                            allgather=2*sums["flags"]+2+2*steps+2*rounds*max(1,levels)
                            +(2 if agreement and not start else 0))
            for family, count in expected.items():
                assert families.pop((tag,rank,family)) == count, (tag,rank,family,count)
        scores[tag] = peaks
        assert total["releases"] > 0
        writer.writerow([tag,n,threads,start,before[0],peaks[0],f"{mean(peaks):.3f}",
                         f"{mean(peaks)*n/512:.4f}",total["associations"],total["releases"],
                         total["migrated_linked"], *(f"{cost[k]/1e6:.3f}" for k in timers)])
    assert not metrics and not families
    for control in ("fixed","marginal"):
        assert scores["conditional"][0] < scores[control][0]
        assert mean(scores["conditional"]) < mean(scores[control])
    assert scores["conditional"] == scores["hybrid"] == [128]*6
    assert scores["octants"] == [64]*6
    return digests


def replay(root, digests):
    sys.path.insert(0, str(here.parents[1]/"pbs"))
    import rigid_balance as runner
    assert root == runner.root
    runner.folder.mkdir()
    for name in ("model.inp", "coords", "A.mol"):
        shutil.copy(here/name, runner.folder)
    shutil.copytree(here/"restart-2", runner.folder/"conditional/restart-2")
    for tag, (shape, threads, start) in cases.items():
        if start:
            runner.launch(tag, shape, threads, None if tag == "single" else "--rebalance-hierarchical", start)
            assert runner.samples[-1][4:] == list(digests[tag].values()), tag
    print("Replayed four saved tails, six digests each")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    agreement = sys.argv[1:] == ["--agreement"]
    hashes = review(agreement)
    if not agreement and len(sys.argv) > 1:
        replay(Path(sys.argv[1]), hashes)
