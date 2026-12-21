"""Verify all contact modes and their reported amounts of work."""
import csv
from pathlib import Path
from itertools import product

with Path(__file__).with_name("candidates.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
models = ("competition","chain","mixed","plane","turnover","rates")
modes = {"mpi":"4", "hybrid":"2", "restart":"3"}
assert len(rows)==36
data = {(r["case"],r["seed"],r["mode"]):r for r in rows}
assert set(data)==set(product(models,("1","123"),modes))
for (model,seed,mode),r in data.items():
    assert r["ranks"]==modes[mode]
    assert 0<=int(r["history"])<=int(r["contacts"])
    assert 0<=int(r["batches"])<=int(r["contacts"])
    if mode!="restart":
        assert int(r["contacts"])>0
    if mode!="restart" or model!="rates":
        assert r["sha256"]==data[model,seed,"mpi"]["sha256"]
assert int(data["rates","123","restart"]["history"])>0
print("36 matches, totals across repeated modes",
      *(sum(int(r[k]) for r in rows) for k in ("contacts","history","batches")))
