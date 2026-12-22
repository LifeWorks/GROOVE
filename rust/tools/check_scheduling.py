"""Recheck per-submission queue choices from archived Kodiak measurements."""
import csv
from collections import Counter
from fractions import Fraction
from itertools import groupby
from pathlib import Path
import sys

queues = {"maggard", "craven", "capybara", "kevlishvili", "zeke"}


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def order(row):
    available, free, pool, waiting, running = (int(row[name]) for name in
        ("eligible_nodes","free_cpus","pool_cpus","waiting","running"))
    assert min(available,free,pool,waiting,running)>=0 and free<=pool
    assert bool(available) == bool(free)
    return waiting, -Fraction(free,pool or 1), -free, -available, running


def check(stage):
    folder = Path(__file__).resolve().parents[1]/"reports"/stage
    runs = {}
    for sub in (("",) if stage=="9ga" else ("","threads","chains","hybrid")):
        records = read(folder/sub/"queue.tsv")
        receipts = read(folder/sub/"receipts.tsv")
        assert len(records)==len(receipts)
        for entry, receipt in zip(records, receipts):
            assert entry["job"] not in runs
            assert all(receipt[k]==entry[k] for k in ("job","test","queue"))
            runs[entry["job"]] = entry
    assert len(runs)=={"9ga":217,"9gb":249,"9gc":272}[stage]
    choices = Counter()
    rows = read(folder/"scheduling/decisions.tsv")
    for job, group in groupby(rows, key=lambda r:r["job"]):
        records = list(group)
        actual = runs.pop(job)
        assert len(records)==5 and {r["queue"] for r in records}==queues
        nodes = 2 if actual["test"] in ("domain_scale","hybrid_nodes") else 1
        for r in records:
            assert r["test"]==actual["test"] and r["selected"]==actual["queue"]
            assert int(r["requested_nodes"])==nodes
            if r["eligibility"]=="prior-start-failures":
                assert r["queue"]=="zeke"
            else:
                assert r["eligibility"]==("resource-match" if int(r["eligible_nodes"])>=nodes
                                          else "insufficient")
        feasible = [r for r in records if r["eligibility"]=="resource-match"]
        winner, = [r for r in feasible if r["queue"]==actual["queue"]]
        assert order(winner)==min(map(order,feasible)), job
        choices[actual["queue"]] += 1
    missing = {"318394","318396","318398"} if stage=="9ga" else set()
    assert set(runs)==missing
    if runs:
        print("Only queue receipts for", sorted(runs), "without the five-queue measurements")
    print(stage, len(rows), "queue observations,", sum(choices.values()), "choices", dict(choices))


if __name__=="__main__":
    if not __debug__ or sys.argv[1:] not in (["9ga"], ["9gb"], ["9gc"]):
        raise SystemExit("use python3 -B check_scheduling.py 9ga, 9gb or 9gc")
    check(sys.argv[1])
