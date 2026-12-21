"""Check zero-time samples independently of continuation and MPI comparisons."""
import csv
from itertools import product
from pathlib import Path

def rows(name):
    with Path(__file__).with_name(name+".tsv").open() as f:
        return list(csv.reader(f, delimiter="\t"))[1:]

before, final = rows("before"), rows("switch_observables")
assert [tuple(r[:4]) for r in final] == list(product(
    ("point","rigid"), ("single","shared","distinct","return"), ("1","123"), ("1e10","4e6")))
assert len(before) == len(final)
for a, b in zip(before,final):
    assert b[5:] == ["1"]*7
    assert int(b[4]) == (10 if b[3]=="1e10" else {"1":2,"123":3}[b[2]])
    assert a == b[:8] + [str(int(b[1]!="return"))] + b[9:]
modes = rows("switch_modes")
assert [(r[0],r[1],(r[2],r[3])) for r in modes] == list(product(
    ("point","rigid"), ("normal","local","resident"), (("4","1"),("2","2"),("1","4"))))
assert all(len({r[4] for r in modes if r[0]==kind}) == 1 for kind in ("point","rigid"))
assert len({r[4] for r in modes}) == 2
print("32 serial controls, 64 serial exchanges, 18 parallel splits")
