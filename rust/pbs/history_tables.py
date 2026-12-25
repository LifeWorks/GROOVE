"""Inventory every column difference in the changed trajectory tables."""
from collections import defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys

ROOT = Path(sys.argv[1])
REPORTS = Path("rust/reports")
OLD = "c8784b2ac791112439c9d98d45d93a3d12d8a158"
NEW = "7819e46c3574645f3af935060864472a6c8aa0a5"
PROFILES = {"timings.tsv", "steps.tsv", "traffic.tsv", "collectives.tsv", "calls.tsv"}


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def save(name, keys, data):
    with (ROOT/name).open("x") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(keys.split())
        out.writerows(data)


def read(stage, record, rev):
    job, name, file = (record[k] for k in ("job", "test", "file"))
    folder = ROOT.parent/f"{job}.bcm11"
    queued = queues[stage][job]
    done = receipts[stage][job]
    assert queued["test"] == done["test"] == name
    assert queued["variables"].split(",")[0] == "REVISION="+rev
    assert done["state"] == "F" and done["exit"] == "0"
    log = (folder/"job.log").read_text().splitlines()
    assert log[0] == "Testing "+rev and log[-1] == "exit=0"
    assert record["dropped"] == "-"
    raw = folder/file
    assert sha256(raw.read_bytes()).hexdigest() == record["observed"], (job, file)
    data = rows(raw)
    assert data and all(None not in r and None not in r.values() for r in data)
    return data


assert sys.argv[2] == NEW and re.fullmatch(r"\d+\.bcm11", sys.argv[3])
review = ROOT.parent/sys.argv[3]
submission, = (r for r in rows(REPORTS/"9qa/reviews/queue.tsv")
               if r["job"]+".bcm11" == review.name)
review_rev = submission["variables"].split(",")[0].removeprefix("REVISION=")
log = (review/"job.log").read_text().splitlines()
assert log[0] == f"Review {review_rev} 9qa partial" and log[-1] == "exit=0"
print("Review", review.name, review_rev)
sources = ("9pa", "9qa")
queues = {s:{r["job"]:r for r in rows(REPORTS/s/"queue.tsv")} for s in sources}
receipts = {s:{r["job"]:r for r in rows(REPORTS/s/"receipts.tsv")} for s in sources}
reference = {(r["test"], r["file"]):r for r in rows(REPORTS/"9pa/comparison.tsv")}
records = rows(review/"comparison.tsv")
changed = [r for r in records if r["match"] == "0"]
profiles = [r for r in changed if r["file"] in PROFILES]
assert len(profiles) == 5 and {r["file"] for r in profiles} == PROFILES
data, fields, values = [], [], []
for new in changed:
    test, file = new["test"], new["file"]
    old = reference[test, file]
    assert old["match"] == "1" and old["observed"] == new["expected"]
    assert new["observed"] != new["expected"]
    if file in PROFILES:
        continue
    left = read("9pa", old, OLD)
    right = read("9qa", new, NEW)
    keys = list(left[0])
    assert len(left) == len(right) and keys == list(right[0])
    cols, touched = defaultdict(list), set()
    for i, (a, b) in enumerate(zip(left, right), 1):
        assert list(a) == list(b) == keys
        for k in keys:
            if a[k] != b[k]:
                values.append([test, file, i, k, a[k], b[k]])
                cols[k].append((a[k], b[k]))
                touched.add(i)
    assert touched
    fixed = [k for k in keys if k not in cols]
    assert set(keys[:3]) <= set(fixed)
    for k, pairs in sorted(cols.items()):
        if all(v.isdecimal() for p in pairs for v in p):
            delta = [int(y)-int(x) for x, y in pairs]
            stats = [sum(x < 0 for x in delta), sum(x > 0 for x in delta), sum(delta)]
        else:
            assert all(re.fullmatch(r"[0-9a-f]{64}", v) for p in pairs for v in p)
            stats = ["-", "-", "-"]
        fields.append([test, file, k, len(pairs), *stats])
    data.append([test, file, old["job"], new["job"], len(left), len(touched),
                 ",".join(fixed), ",".join(sorted(cols)), old["observed"], new["observed"]])
    print(test, file, len(touched), len(left), sorted(cols))
assert len(data)+len(profiles) == len(changed)
save("tables.tsv", "test file previous current rows changed fixed columns old_sha256 new_sha256", data)
save("fields.tsv", "test file field changed decreases increases delta", fields)
save("values.tsv", "test file row field previous current", values)
print(len(records), "tables", len(profiles), "profiles", len(data), "other differences",
      len(values), "changed cells")
