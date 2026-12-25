"""Compare the raw communications recorded by two fixed solver revisions."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import csv
import sys

ROOT = Path(sys.argv[1])
REPORTS = Path("rust/reports")
OLD = "c8784b2ac791112439c9d98d45d93a3d12d8a158"
NEW = "7819e46c3574645f3af935060864472a6c8aa0a5"
REVIEW = ROOT.parent/"349471.bcm11"
CLOCKS = ["host", "communication_ns", "step_ns", "partition_ns",
          "pack_ns", "post_ns", "wait_ns", "unpack_ns"]
CASES = [
    ("9if_reactions",348683,349372,"steps",1680,CLOCKS),
    ("9if_reactions",348683,349372,"timings",84,CLOCKS),
    ("shards",348763,349397,"traffic",21,CLOCKS[1:4]),
    ("9is_fixed_workers_retry",348660,349357,"collectives",420,["elapsed_ns"]),
    ("9iu_correlated",348720,349358,"calls",200,["elapsed_ns"]),
]


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def save(file, fields, data):
    with (ROOT/file).open("x") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(fields.split())
        out.writerows(data)


def clean(data, ignored):
    fields = list(data[0])
    assert len(fields) == len(set(fields)) and set(ignored) < set(fields)
    assert all(list(row) == fields and None not in row.values() for row in data)
    return [{k:v for k,v in row.items() if k not in ignored} for row in data]


def inputs(stage, test, job, rev, name, length, excluded):
    folder = REPORTS/stage
    row, = (r for r in rows(folder/"queue.tsv") if r["test"] == test)
    receipt, = (r for r in rows(folder/"receipts.tsv") if r["test"] == test)
    path = ROOT.parent/f"{job}.bcm11"
    assert receipt["job"] == row["job"] == str(job)
    assert row["variables"].split(",")[0] == "REVISION="+rev
    assert receipt["exit"] == "0" and receipt["state"] == "F"
    log = (path/"job.log").read_text().splitlines()
    assert log[0] == "Testing "+rev and log[-1] == "exit=0"
    file = name+".tsv"
    record = folder if stage == "9pa" else REVIEW
    ref, = (r for r in rows(record/"comparison.tsv") if r["job"] == str(job) and r["file"] == file)
    assert ref["test"] == test and ref["dropped"].split() == excluded
    raw = path/file
    data = clean(rows(raw),excluded)
    assert len(data) == length
    normalized = "\t".join(data[0])+"\n"+"".join("\t".join(r.values())+"\n" for r in data)
    digest = sha256(normalized.encode()).hexdigest()
    assert digest == ref["observed"]
    files.append([test,job,file,length,sha256(raw.read_bytes()).hexdigest(),digest])
    return data


def first_attempt(name, test, corrected):
    folder = REPORTS/"9qa"
    fix, = (r for r in rows(folder/"driver_corrections.tsv") if r["test"] == test)
    receipt, = (r for r in rows(folder/"attempts/receipts.tsv") if r["job"] == fix["original"])
    assert receipt["test"] == test and receipt["exit"] == "1" and fix["issue"] == "401"
    attempt = ROOT.parent/(fix["original"]+".bcm11")
    if name == "collectives":
        actual = clean(rows(attempt/"collectives.tsv"), ["elapsed_ns"])
        assert actual == corrected
    else:
        stderr = (attempt/"one-log/1/rank.0/stderr").read_text().splitlines()
        actual = [line.split()[1:4] for line in stderr if line.startswith("collective_profile ")]
        assert actual == [[r["rank"],r["family"],r["calls"]] for r in corrected if r["case"] == "one"]
    print(fix["original"],len(actual),"monitor rows match driver",fix["driver"])


def identity(row, fields):
    return ",".join(row[k] for k in fields.split())


def totals(row):
    return identity(row,"series ranks threads repeat rank")


assert sys.argv[2] == NEW
files, changes, calls = [], [], []
summed = [Counter(),Counter()]
seen = set()
for test,old,new,name,length,skip in CASES:
    a,b = (inputs(stage,test,job,rev,name,length,skip)
           for stage,job,rev in (("9pa",old,OLD),("9qa",new,NEW)))
    monitor = name in ("collectives","calls")
    if monitor:
        first_attempt(name,test,b)
    for i,(left,right) in enumerate(zip(a,b),1):
        measure = "calls" if monitor else "bytes"
        before,after = int(left.pop(measure)),int(right.pop(measure))
        assert left == right, (name,i,left,right)
        diff = after-before
        if monitor:
            rank = totals(left) if name == "collectives" else identity(left,"case shape threads start rank")
            start = int(left.get("start",0))
            family = left["family"]
            expected = {"broadcast":-2,"allgather":2}.get(family,0) if not start else 0
            assert diff == expected
            calls.append([name,i,rank,start,family,before,after,diff])
        else:
            rank = identity(left,"case rank") if name == "traffic" else totals(left)
            step = int(left.get("step",0))
            assert diff%3 == 0
            if name == "steps":
                assert 1 <= step <= 20 and (rank,step) not in seen
                seen.add((rank,step))
                summed[0][rank] += before
                summed[1][rank] += after
            if name == "timings":
                assert all((rank,t) in seen for t in range(1,21))
                assert before == summed[0].pop(rank) and after == summed[1].pop(rank)
            changes.append([name,i,rank,step,before,after,diff])
    print(name,length,"paired rows")
assert not any(summed)
save("sources.tsv","test job file rows raw_sha256 compared_sha256",files)
save("bytes.tsv","table row rank_key step before after delta",changes)
save("families.tsv","table row rank_key start family before after delta",calls)
