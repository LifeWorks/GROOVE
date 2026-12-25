"""Rebuild the mixed import and native replay counts, preserving refusals."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent
STAGE = sys.argv[1] if sys.argv[1:] else ROOT.name
assert re.fullmatch(r"9[a-z]{2}",STAGE)


def read(name):
    with (ROOT.parent/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


refs = {(r["case"],r["step"]):r for r in read("9rq/archive.tsv")}
results = read(STAGE+"/exchange.tsv")
totals = defaultdict(Counter)
for i,r in enumerate(results):
    ref = refs.pop((r["case"],r["step"]))
    obs = dict(x.split() for x in ref["labels"].split(","))
    assert int(r["bound"]) == int(obs.get("bonds",0))+int(obs.get("pairs","0"))
    assert (i<183)==bool(int(r["bound"]))
    counts = dict(rows=1)
    for key in ("own","read","cut","native","recut"):
        assert r[key] in ("0","1")
        counts[key] = int(r[key])
    if r["read"]=="0":
        failure = "nerdss-rs: "+("C++ contact writer or reaction mismatch" if STAGE=="9rr" else "overlapping free pair")
        assert r["reason"] == failure
        assert all(r[k]=="0" for k in ("native","recut","cut"))
        assert r["final_sha256"]=="-"
        counts["overlap" if "overlap" in r["reason"] else "mismatch"]=1
    else:
        assert r["cut"]==r["native"]==r["recut"]=="1" and r["reason"]=="-"
        assert re.fullmatch("[a-f0-9]{64}",r["final_sha256"])
        counts["frames"]=10-int(r["step"])
        for metric in ("state","pose","labels","associations","rng"):
            counts[metric]=int(r[metric])
            assert 0<=counts[metric]<=counts["frames"]
    for label in ("all",r["case"].split("-")[1]):
        totals[label].update(counts)
assert len(results)==640 and not refs
assert totals["all"]["own"]==640
if STAGE=="9rr":
    assert totals["all"]["mismatch"]==640
    assert (ROOT/"prior.tsv").read_bytes()==(ROOT.parent/"9rm/exchange.tsv").read_bytes()
else:
    assert totals["all"]["overlap"]==17 and totals["all"]["read"]==623
keys="rows own read cut native recut overlap mismatch frames state pose labels associations rng".split()
print("case",*keys,sep="\t")
for label,c in sorted(totals.items()):
    print(label,*(c[key] for key in keys),sep="\t")
