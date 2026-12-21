"""Verify the complete product of the two stateful comparison grids."""
import csv
from itertools import product
from pathlib import Path


def read(name, grid, mismatches=0):
    with Path(__file__).with_name(name + ".tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert [tuple(r.values())[:4] for r in rows] == list(product(*grid))
    assert sum(r["result"] == "different" for r in rows) == mismatches
    for r in rows:
        assert r["labels"] == r["counts"] == r["native"] == "1"
        assert r["result"] == ("same" if r["xyz"] == r["rng"] == "1" else "different")
        if name.startswith("state_"):
            assert r["from_cpp"] == r["to_cpp"] == "1"
        if "guard" in r:
            assert [int(r[key]) for key in ("first", "second")] == [
                int(s == r["state"] and r["guard"] != "P") for s in r["order"]]
        else:
            assert r["cpp_change"] == r["rs_change"]
            assert int(r["peak"]) == int(r["rate"] != "1e10")
            if r["rate"] == "0":
                assert r["rs_change"] == ("2" if r["mode"] == "catalytic" else "-")
    return rows


binding = ("UP", ("absent", "U", "P"), ("UP", "PU"), ("held", "cycle"))
release = ("cq", ("0", "1e6", "1e10"), ("forward", "reverse"), ("free", "catalytic"))
before = read("before", release, 8)
assert sum(r["rng"] == "0" for r in before) == 4
for old, new, grid in (("binding", "state_binding", binding), ("repaired", "state_release", release)):
    for a, b in zip(read(old, grid), read(new, grid)):
        assert a.items() <= b.items()
print("48 fresh and native comparisons, 96 serial exchanges, 8 original differences")
