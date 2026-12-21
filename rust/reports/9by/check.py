"""Verify owners by absolute step and compare final snapshots across modes."""
import csv
from itertools import product
from pathlib import Path

def load(name):
    with Path(__file__).with_name(name+".tsv").open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

modes={"mpi":4,"hybrid":2,"restart":3}
cases=list(product(("turnover","loss","child"),("1","123"),modes))
runs=load("candidates")
assert [(r["case"],r["seed"],r["mode"]) for r in runs]==cases
digests={}
for r in runs:
    assert int(r["ranks"])==modes[r["mode"]]
    assert digests.setdefault((r["case"],r["seed"]),r["sha256"])==r["sha256"]
rows=load("edits")
assert [(r["case"],r["seed"],r["mode"],int(r["step"])) for r in rows]==[
    (case,seed,mode,t) for case,seed,mode in cases for t in range(4 if mode=="restart" else 1,11)]
for r in rows:
    t=int(r["step"])
    n=modes[r["mode"]]
    assert int(r["ranks"])==n and int(r["owner"])==1+(t-1)%(n-1)
    assert int(r["births"])==int(t>1 or r["case"]=="child")
    assert int(r["deaths"])==int(t>2 and r["case"]=="loss")
print("18 output comparisons, 162 population passes, 154 births, 46 removals")
