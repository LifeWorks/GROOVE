"""Reconcile the original and supplemented results without running solvers."""
import csv
from collections import Counter
from pathlib import Path
import re

BASE = Path(__file__).resolve().parent.parent
FIXED = "4b589bc8bcdd8c13dbb72addb0f229f70c9f98ce"
IMPORT = "39a71a6460f9342e3e03c3cb5aa1941bd0661915"


def rows(stage, name):
    with (BASE / stage / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def index(stage, name):
    data = rows(stage, name)
    result = {(r["case"], int(r["step"])): r for r in data}
    assert len(result) == len(data)
    return result


def check_jobs(stage, runs):
    queue = rows(stage, "queue")
    receipts = rows(stage, "receipts")
    assert len(queue) == len(receipts) == len(runs)
    jobs = {r["test"]: r["job"] for r in queue}
    assert {r["test"]: r["job"] for r in receipts if r["state"] == "F"} == jobs
    for r in queue:
        assert r["variables"].split(",")[0] == "REVISION=" + runs[r["test"]][0]
    for r in receipts:
        name = r["test"]
        code = runs[name][1]
        assert int(r["exit"]) == code
        log = (BASE / stage / (r["job"] + ".log.txt")).read_text()
        assert log.rstrip().endswith("exit=" + str(code))
        if len(runs[name]) == 3:
            total = sum(map(int, re.findall(r"^test result: ok\. (\d+) passed", log, re.M)))
            assert total == runs[name][2], (name, total)


def first_step():
    check_jobs("9sq", {"before": ("31d8bb8200e509cb2358fa64d3ee66d922b4bdc9", 1), "after": (FIXED, 0),
                       "serial": (FIXED, 0, 929), "functional": (FIXED, 0, 808)})
    old, new = [rows("9sq", v) for v in ["before", "after"]]
    assert len(old) == len(new) == len({r["case"] for r in old}) == 24
    for a, b in zip(old, new):
        assert all(a[k] == b[k] for k in ("case", "free", "total"))
        assert a["free"] in ("0", "1") and a["accepted"] == "1"
        assert b["accepted"] == "0" and b["reason"].endswith("impossible state observable")


def verify():
    check_jobs("9sr", {"serial": (IMPORT, 0, 930), "functional": (IMPORT, 0, 809), "witness": (IMPORT, 0)})
    separate, combined = [index(v, "archive") for v in ("9rq", "9rw")]
    original, current = [index(v, "exchange") for v in ("9ry", "9sr")]
    free = index("9sr", "free")
    refused = index("9rs", "refused")
    assert len(current) == 640 and len(refused) == 17
    assert original.keys() == current.keys() == free.keys() == separate.keys() == combined.keys()
    stats = {}
    fields = "state pose labels associations rng".split()
    for key, record in current.items():
        case, t = key
        kind = case.split("-")[1]
        amb = kind in ("middle", "last", "double")
        baseline = original[key]
        proof = free[key]
        values = dict(item.split() for item in separate[key]["labels"].split(","))
        amount = int(values.get("up", 0)) + int(values.get("down", 1)) - 1 + int(kind in ("lead", "before"))
        total = amount + int(values["net"]) + int(values.get("bonds", 0))
        assert amount == int(proof["free"]) and total == int(proof["total"])
        assert combined[key]["labels"] == f"net {total}"
        assert combined[key]["gsl"] == separate[key]["gsl"]
        assert proof["default"] == baseline["reason"]
        assert ("require PS1" in proof["default"]) == amb and record["own"] == "1"
        if not amb:
            assert record == baseline
        counts = stats.setdefault(kind, Counter())
        counts.update(rows=1, ambiguous=int(amb))
        if key in refused:
            assert record["reason"] == "nerdss-rs: overlapping free pair"
            assert proof["final_free"] == proof["final_total"] == "-"
            counts.update(overlap=1, both=int(amb))
            continue
        assert record["reason"] == "-" and len(record["final_sha256"]) == 64
        assert all(record[k] == "1" for k in ("read", "cut", "native", "recut"))
        assert int(proof["final_free"]) >= amount
        if t == 10:
            assert int(proof["final_total"]) == total and int(proof["final_free"]) == amount
        counts.update(new=int(amb), prior=int(not amb), frames=10-t)
        for field in fields:
            count = int(record[field])
            assert 0 <= count <= 10-t
            counts[field] += count
    stats["all"] = sum(stats.values(), Counter())
    keys = "rows ambiguous prior new overlap both frames".split() + fields
    assert [stats["all"][k] for k in keys] == [640, 240, 392, 231, 17, 9, 2781, 2334, 1160, 2320, 2573, 1187]
    print("order", *keys, sep="\t")
    for name in sorted(stats):
        print(name, *(stats[name][k] for k in keys), sep="\t")


if __name__ == "__main__":
    assert __debug__
    first_step()
    verify()
