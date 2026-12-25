"""Reconcile every archived segment step and the contacts removed on each owner."""
from collections import Counter, defaultdict
import csv
import math
from pathlib import Path
import sys

BASE = Path(__file__).resolve().parent
GROUP = sys.argv[1] if sys.argv[1:] else "fixed"
assert GROUP in ("fixed","population","rates","planar","additions")
ROOT = BASE if GROUP=="fixed" else BASE.parent/"9rv"/GROUP


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def key(r):
    return (r["test"],int(r["row"]),int(r["step"]))


def check():
    delta = {(r["test"],int(r["row"]),r["field"]):(r["previous"],r["current"])
             for r in rows(BASE.parent/"9rp/values.tsv")}
    left = defaultdict(list)
    for r in rows(ROOT/"removed.tsv"):
        left[key(r)].append(r)
    sums = defaultdict(Counter)
    steps = set()
    counts = defaultdict(Counter)
    for f in rows(ROOT/"frames.tsv"):
        k = key(f)
        test,i,t = k
        assert k not in steps
        steps.add(k)
        n = int(f["ranks"])
        cut = left.pop(k,[])
        pairs = set()
        ranks = set()
        remote = 0
        assert int(f["live"])>0 or not cut
        for r in cut:
            a,b,c = (int(r[name]) for name in ("point","peer","partner"))
            assert 0<=a<b and c>=0 and c not in (a,b) and (a,b) not in pairs
            pairs.add((a,b))
            local,other = int(r["owner"]),int(r["other_rank"])
            assert 0<=local<n and 0<=other<n
            ranks.add(local)
            remote += int(local!=other)
            assert all(math.isfinite(float(r[v])) and float(r[v])>0 for v in ("distance","weight"))
        old,new = int(f["previous"]),int(f["current"])
        assert old-new==int(f["removed"])==len(cut)
        assert int(f["changed_ranks"])==len(ranks)
        counts[test,i].update(previous=old,current=new,removed=len(cut),remote=remote)
        sums[test].update(steps=1,shards=n,affected=int(bool(cut)),changed=len(ranks),
                          previous=old,current=new,removed=len(cut),remote=remote)
    assert not left
    if GROUP=="fixed":
        tables = {r["test"]:r for r in rows(BASE.parent/"9rp/tables.tsv")
                  if r["file"] in ("snapshots.tsv","pairs.tsv","rules.tsv")}
        assert len(counts)==150 and sums.keys()==tables.keys()
        for test,record in tables.items():
            assert int(record["changed"])==sum(t==test for t,i in counts)
        expected = {(t,i) for t,i,k in delta if t in tables}
        assert counts.keys()==expected
    else:
        tables = {r["test"]:r for r in rows(ROOT/"inputs.tsv")}
        assert sums.keys()==tables.keys()
        expected = set()
        for r in rows(ROOT/"segments.tsv"):
            test,i = r["test"],int(r["row"])
            assert (test,i) not in expected
            expected.add((test,i))
            for field in ("history","later","remote","new_peer"):
                old,new = r[field+"_old"],r[field+"_new"]
                if field=="history":
                    c = counts[test,i]
                    assert (int(old),int(new))==(c["previous"],c["current"])
                if old!=new and test not in ("9ic_planar_b","9ic_planar_ab"):
                    assert delta[test,i,field]==(old,new)
        assert expected==counts.keys()
        for test,r in tables.items():
            assert sums[test]["removed"]==int(r["removed"])
            assert int(r["changed"])==sum(t==test for t,i in counts)
    for (test,i),c in counts.items():
        assert c["removed"]>0
        if (test,i,"histories") in delta:
            assert delta[test,i,"histories"]==(str(c["previous"]),str(c["current"]))
            if tables[test]["file"]=="pairs.tsv":
                a,b=delta.get((test,i,"remote"),("0","0"))
                assert int(a)-int(b)==c["remote"]
        sums[test].update(segments=1)
    sums["all"]=sum(sums.values(),Counter())
    fields = "segments steps shards affected changed previous current removed remote".split()
    print("test",*fields,sep="\t")
    for test,c in sorted(sums.items()):
        print(test,*(c[k] for k in fields),sep="\t")


if __name__=="__main__":
    check()
