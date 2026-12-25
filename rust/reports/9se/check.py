"""Reconcile every delayed difference with the template transition records."""
import ast
from collections import Counter
import csv
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def key(r):
    return tuple(r[k] for k in "stage case origin step delay first_order restored_order".split())


cuts = {key(r) for r in read(ROOT.parent/"9sc/after.tsv") if r["order"]=="0"}
changes = {(k,n) for k in cuts for n in ("191","208")}
rows = read(ROOT/"fields.tsv")
old = read(ROOT/"original.tsv")
assert len(cuts)==65 and len(rows)==len(old)==130
deltas = Counter()
for a,b in zip(old,rows):
    assert all(a[k]==v for k,v in b.items() if k not in ("old_slots","new_slots"))
    assert b["old_slots"]==b["new_slots"]=="0,0 1,1 2,2 3,3"
    assert b["delay"]=="2" and b["section"]=="templates"
    changes.remove((key(b),b["line"]))
    left,right = (ast.literal_eval(b[k]).split() for k in ("before","after"))
    if b["line"]=="191":
        for v in (left,right):
            assert len(v)==int(v[0])+1 and all(Decimal(t)>0 for t in v[1:])
        assert left[1:]==right[1:len(left)] and len(right)>len(left)
        deltas["lifetimes"]+=len(right)-len(left)
    else:
        assert len(left)==len(right)==16 and left[1:]==right[1:]==["0"]*15
        assert int(right[0])>int(left[0])
        deltas["matrix"]+=int(right[0])-int(left[0])
assert not changes
print("cuts","lines","added_lifetimes","matrix_increment",sep="\t")
print(len(cuts),len(rows),deltas["lifetimes"],deltas["matrix"],sep="\t")
