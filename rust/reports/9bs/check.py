"""Check the separated-line control and cross-mode continuation matrix."""
from itertools import product
import csv
from pathlib import Path

def load(name):
    with Path(__file__).with_name(name+".tsv").open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

seeds=("1","17","123","832")
rows=load("many")
assert len(rows)==48
assert {(r["case"],r["model"],r["seed"]) for r in rows}==set(
    product(("y","z","diagonal","close"),("model","988.19","release"),seeds))
for r in rows:
    assert r["outcome"]=="same" and r["xyz"]==r["count"]==r["rng"]=="0"
    assert int(r["steps"])==(64 if r["model"]=="release" else 20)
    if r["model"]=="release":
        assert int(r["peak"])>=2
modes=load("results")
assert len(modes)==32
assert {(r["promoter"],r["seed"],r["mode"]) for r in modes}==set(
    product(("y","z"),seeds,("rayon","mpi","hybrid","halo")))
for axis,seed in product(("y","z"),seeds):
    assert len({r["sha256"] for r in modes if (r["promoter"],r["seed"])==(axis,seed)})==1
print("48 independent-track controls and native splits, 32 execution-mode splits")
