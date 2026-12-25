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
assert STAGE in ("9rx","9ry")
shared = read(STAGE+"/shared.tsv")
assert shared == read("9rx/shared.tsv")
keys = set()
for r in shared:
    case,step = r["case"],r["step"]
    initial,up,down,net,bonds,free,total = (int(r[k]) for k in
        "initial up down net bonds free total".split())
    assert initial==int(case.split("-")[1] in ("before","lead"))
    assert free==initial+up+down and total==free+net+bonds
    assert min(up,down,bonds,free) >= 0
    assert (case,step) not in keys
    keys.add((case,step))
assert keys==refs.keys()
prior = {(r["case"],r["step"]):r for r in read("9rs/exchange.tsv")}
results = read(STAGE+"/exchange.tsv")
totals = defaultdict(Counter)
for i,r in enumerate(results):
    ref = refs.pop((r["case"],r["step"]))
    prev = prior.pop((r["case"],r["step"]))
    assert r["bound"]==prev["bound"]
    needs = STAGE=="9rx" or r["case"].split("-")[1] in ("middle","last","double")
    assert r["read"]==("0" if needs else prev["read"])
    obs = dict(x.split() for x in ref["labels"].split(","))
    assert int(r["bound"]) == int(obs.get("bonds",0))+int(obs.get("pairs","0"))
    assert (i<183)==bool(int(r["bound"]))
    counts = dict(rows=1)
    for key in ("own","read","cut","native","recut"):
        assert r[key] in ("0","1")
        counts[key] = int(r[key])
    if r["read"]=="0":
        failure = "nerdss-rs: "+("shared free and contact labels require PS1 counters" if needs else "overlapping free pair")
        assert r["reason"] == failure
        assert all(r[k]=="0" for k in ("native","recut","cut"))
        assert r["final_sha256"]=="-"
        counts["ambiguous" if needs else "overlap"]=1
        counts["also_overlap"]=int(needs and prev["read"]=="0")
        counts["excluded_return"]=int(int(r["step"])<10)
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
assert not prior
a = totals["all"]
assert (a["read"],a["ambiguous"],a["overlap"],a["also_overlap"])==(
    (0,640,0,17) if STAGE=="9rx" else (392,240,8,9))
keys="rows own read cut native recut overlap ambiguous also_overlap excluded_return frames state pose labels associations rng".split()
print("case",*keys,sep="\t")
for label,c in sorted(totals.items()):
    print(label,*(c[key] for key in keys),sep="\t")
