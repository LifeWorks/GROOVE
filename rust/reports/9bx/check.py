"""Verify the dense explicit contact threshold and keep the original divergences."""
import csv
from itertools import product
from pathlib import Path


def load(name):
    with Path(__file__).with_name(name+".tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


prior=load("before")
assert len(prior)==24 and sum(r["result"]=="different" for r in prior)==10
rows=load("dense_plane")
expected=list(product((12,15,16,20,30,31,32,64),(2,4),(1,123)))
assert [(int(r["points"]),int(r["radius"]),int(r["seed"])) for r in rows] == expected
for r in rows:
    assert r["points"]==r["contacts"]
    assert int(r["substeps"])==(10 if int(r["points"])>30 else 1)
    assert r["result"]=="same" and r["native"]=="1"
    assert r["xyz"]==r["rng"]==r["count"]=="-"
assert max(int(r["attempts"]) for r in rows)==2
print("32 exact trajectories and native splits, 16 with substeps")
