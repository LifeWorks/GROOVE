"""Check the per-owner removal evidence and both saved contact totals."""
from collections import Counter, defaultdict
from pathlib import Path
import csv
import math

ROOT = Path(__file__).resolve().parent


def rows(file):
    with (ROOT/(file+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def key(row):
    return row["shape"], row["seed"], row["case"], int(row["step"])


def verify():
    removed = defaultdict(list)
    for r in rows("removed"):
        removed[key(r)].append(r)
    records = rows("frames")
    assert len({key(r) for r in records}) == len(records) == 608
    totals = defaultdict(Counter)
    changed = set()
    all_cases = set()
    for r in records:
        old,a,new,b,n = (int(r[k]) for k in ("old","old_added","new","new_added","removed"))
        k = key(r)
        all_cases.add(k[:-1])
        bundle = removed.pop(k,[])
        assert old-new == a-b == n == len(bundle)
        assert 0 <= b <= new and 0 <= a <= old
        if n:
            changed.add(k[:-1])
        pairs = set()
        partners = {}
        for event in bundle:
            i,j,p = (int(event[col]) for col in ("owner","peer","partner"))
            assert i < j and len({i,j,p}) == 3 and j >= int(r["batch"])
            assert 0 <= int(event["rank"]) < int(r["ranks"])
            assert event["channel"] == "0"
            assert (i,j) not in pairs
            pairs.add((i,j))
            assert partners.setdefault(j,p) == p and partners.setdefault(p,j) == j
            assert all(0. < float(event[k]) < math.inf for k in ("distance","weight"))
        assert all(i not in partners for i,j in pairs)
        totals[r["shape"]].update(steps=1,shards=int(r["ranks"]),changed=int(n>0),old=old,new=new,removed=n)
    assert not removed and len(all_cases)==144
    print("shape","segments","changed_segments","steps","shards","changed_steps","old","new","removed",sep="\t")
    for shape,count in (("box",36),("sphere",35)):
        assert sum(k[0]==shape for k in changed)==count
        print(shape,sum(k[0]==shape for k in all_cases),count,*totals[shape].values(),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
