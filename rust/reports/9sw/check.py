"""Reconcile mixed and two-lipid histories with the original comparison tables."""
import csv
from collections import Counter
from pathlib import Path
import math
import re

REPORTS = Path(__file__).resolve().parent.parent
REVISION = "d7c8d7245e41b94c25623f5d24ec7522222f85ba"
FIELDS = "state pose labels associations rng".split()


def data(stage, name):
    with (REPORTS / stage / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def rows(stage, name):
    records = data(stage, name)
    keyed = {(row["case"], int(row["step"])): row for row in records}
    assert len(records) == len(keyed)
    return keyed


def jobs(stage, revision, tests):
    queue = data(stage, "queue")
    receipts = data(stage, "receipts")
    assert len(queue) == len(receipts) == len(tests)
    assert all(r["variables"].startswith("REVISION=" + revision) for r in queue)
    assert {r["job"] for r in queue} == {r["job"] for r in receipts}
    for r in receipts:
        code, count = tests[r["test"]]
        assert r["state"] == "F" and r["exit"] == str(code)
        if count:
            text = (REPORTS/stage/(r["job"]+".log.txt")).read_text()
            assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed", text, re.M))) == count


def summarize(stage, fresh, cuts):
    stats = {}
    assert fresh.keys() == cuts.keys()
    for key, pose in fresh.items():
        case, step = key
        row = cuts[key]
        group = "sheet" if "-sheet" in case else "mirror" if "mirror" in case else "mixed"
        counts = stats.setdefault(group, Counter())
        assert row["own"] == "1" and (pose["stock"] == "0") == (group != "mirror")
        counts["rows"] += 1
        for field in FIELDS:
            counts["fresh_" + field] += int(pose[field])
        if "forward" in case:
            assert all(pose[field] == "1" for field in FIELDS)
        for i, kind in enumerate("AB"):
            z = float(pose["rust_" + kind + "z"])
            fixed = group == "sheet" or (i == 0) == ("catalyst" in case)
            assert z == -50 if fixed else z >= -50
        delta = math.dist(*[[float(pose["cpp_" + k + a]) for a in "xyz"] for k in "AB"])
        if group == "mirror":
            assert row["reason"].endswith("C++ site partner or rule index mismatch")
            counts["site"] += 1
        elif row["reason"].endswith("overlapping free pair"):
            assert delta < 2
            counts["overlap"] += 1
        elif row["reason"].endswith("ambiguous C++ contact history source"):
            assert stage == "9sy" and step == 9 and delta > 7.35
            counts["ambiguous"] += 1
        else:
            assert all(row[field] == "1" for field in ("read", "cut", "native", "recut")), key
            assert row["reason"] == "-" and len(row["final_sha256"]) == 64
            counts["exact"] += 1
            counts["tail"] += 10 - step
            for field in FIELDS:
                counts[field] += int(row[field])
            continue
        assert row["read"] == "0"
    return stats


def check():
    jobs("9sv", "2b4dc25e46f609fc18525697edc5560f950c2191", {"space": (0,69), "serial": (101,0),
         "functional": (101,0), "exchange": (1,0)})
    assert not rows("9sv", "exchange") and not rows("9sv","fresh")
    jobs("9sw", REVISION, {"space": (0,69), "serial": (0,931), "functional": (0,810), "exchange": (1,0)})
    jobs("9sy", REVISION, {"exchange": (1,0)})
    jobs("9sz", REVISION, {"directions": (0,0)})
    fresh = rows("9sw", "fresh")
    original = rows("9sw", "exchange")
    assert len(fresh) == 400
    stats = summarize("9sw", fresh, original)
    assert (stats["mixed"]["exact"], stats["mixed"]["overlap"], stats["mirror"]["site"]) == (311,9,80)
    sheet = summarize("9sy", rows("9sy","fresh"), rows("9sy","exchange"))["sheet"]
    assert (sheet["exact"], sheet["overlap"], sheet["ambiguous"]) == (139,19,2)
    stats["sheet"] = sheet
    controls = rows("9sz","directions")
    assert len(controls) == 240
    old = 0
    for key, row in controls.items():
        earlier = fresh[key]
        assert all(row["old_"+k] == earlier[k] and row[k] == "1" for k in FIELDS)
        assert row["cpp_gsl"] == row["rust_gsl"]
        assert row["old_net"] == earlier["cpp_net"] and row["rust_net"] == earlier["rust_net"]
        assert int(row["rust_net"]) == int(row["cpp_up"]) - int(row["cpp_back"])
        assert float(row["error"]) <= 1e-10
        old += all(int(row["old_"+k]) for k in FIELDS)
    assert old == 34
    keys = ["rows", "exact", "site", "overlap", "ambiguous"] + ["fresh_"+k for k in FIELDS] + ["tail", *FIELDS]
    print("group", *keys, sep="\t")
    for key, summary in sorted(stats.items()):
        print(key, *(summary[k] for k in keys), sep="\t")


if __name__ == "__main__":
    assert __debug__
    check()
