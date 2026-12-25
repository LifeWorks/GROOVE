"""Summarize traffic and collective changes with all comparison hashes retained."""
from collections import Counter, defaultdict
from pathlib import Path
import csv
import re

ROOT = Path(__file__).resolve().parent


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


files = read(ROOT/"sources.tsv")
assert len(files) == 10 and len({(r["job"],r["file"]) for r in files}) == 10
for r in files:
    assert all(re.fullmatch("[0-9a-f]{64}",r[k]) for k in ("raw_sha256","compared_sha256"))
    path = ROOT.parent/("9pa" if int(r["job"]) < 349000 else "9qa")/"comparison.tsv"
    if path.exists():
        ref, = (row for row in read(path) if row["job"] == r["job"] and row["file"] == r["file"])
        assert ref["observed"] == r["compared_sha256"] and ref["test"] == r["test"]

summary = defaultdict(Counter)
counts = Counter()
sums = defaultdict(Counter)
families = defaultdict(set)
steps = set()
for name in ("bytes","families"):
    for row in read(ROOT/(name+".tsv")):
        table,rank = row["table"],row["rank_key"]
        counts[table] += 1
        assert counts[table] == int(row["row"])
        a,b,d = (int(row[k]) for k in ("before","after","delta"))
        assert b-a == d
        metric = "bytes"
        if name == "families":
            metric = row["family"]
            start = int(row["start"])
            assert start in (0,2)
            assert metric not in families[table,rank,start]
            families[table,rank,start].add(metric)
            assert d == (0 if start else {"allgather":2,"broadcast":-2}.get(metric,0))
            metric = ("resume-" if start else "fresh-")+metric
        elif table == "steps":
            pair = (rank,int(row["step"]))
            assert pair not in steps and 1 <= pair[1] <= 20
            steps.add(pair)
            sums[rank].update(before=a,after=b)
        elif table == "timings":
            assert all((rank,t) in steps for t in range(1,21))
            assert sums.pop(rank) == Counter(before=a,after=b)
        else:
            assert table == "traffic"
        summary[table,metric].update(rows=1,changed=int(d!=0),before=a,after=b,delta=d)
assert counts == dict(steps=1680,timings=84,traffic=21,collectives=420,calls=200)
assert not sums and len(steps)==1680 and len(families)==124
assert all(v == {"allgather","alltoall","broadcast","scatter","gather"} for v in families.values())
assert Counter((key[0],key[2]) for key in families) == {("collectives",0):84,("calls",0):25,("calls",2):15}
print("table","metric","rows","changed","before","after","delta",sep="\t")
for (table,metric),count in sorted(summary.items()):
    print(table,metric,*(count[k] for k in ("rows","changed","before","after","delta")),sep="\t")
