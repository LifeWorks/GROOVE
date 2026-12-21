"""Check eligibility, event order and serial agreement at each starting pose."""
import csv
from itertools import product
from pathlib import Path

grid = set(product(("box", "sphere", "wall"), ("UU", "UP", "PU", "PP"),
                   ("held", "cycle", "early", "delayed"), ("17", "123")))
changed = activated = 0
with Path(__file__).with_name("state_competition.tsv").open() as f:
    for r in csv.DictReader(f, delimiter="\t"):
        key = tuple(r[k] for k in "shape gate mode seed".split())
        grid.remove(key)
        shape, gate, mode, seed = key
        assert r["run"] == "ok" and r["counts"] == r["xyz"] == r["rng"] == "-", key
        assert all(r[k] == "1" for k in "labels native from_cpp to_cpp".split()), key
        trace = r["partners"]
        assert len(trace) == 11 and trace[0] == "." and set(trace) <= set(".CB")
        when = 11 if r["change"] == "-" else int(r["change"])
        if mode in ("cycle", "held"):
            assert when == 11
        if mode == "early":
            assert when == 1
        changed += when <= 10
        activated += when == 1 and trace[1] != "."
        for i, partner in enumerate(trace):
            if partner != ".":
                assert gate["CB".index(partner)] == ("P" if i >= when else "U"), key
        if mode == "held" and gate == "UU" and seed == "123":
            assert trace[1:] == ("C" if shape == "box" else "B") * 10
assert not grid and (changed, activated) == (42, 13)
print("96 traces and native splits, 192 serial exchanges, 13 immediate captures")
