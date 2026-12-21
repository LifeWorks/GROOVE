"""Check both addition sizes, all reaction modes and both serial directions."""
import csv
from itertools import product
from pathlib import Path

grid = set(product(("held", "cycle", "switch"), ("1", "17", "123", "832"), ("1", "12")))
captures = []
with Path(__file__).with_name("body_add.tsv").open() as f:
    for row in csv.DictReader(f, delimiter="\t"):
        key = tuple(row[k] for k in ("mode", "seed", "copies"))
        grid.remove(key)
        assert all(row[k] == "1" for k in "native in_counts in_xyz in_rng out_counts out_xyz out_rng".split())
        trace = row["partners"]
        assert len(trace) == 10 and set(trace) <= set(".BCDE")
        if set(trace) & set("DE"):
            captures.append(trace)
assert not grid and len(captures) == 4 and "B.B......E" in captures
print("24 native splits, 48 serial comparisons, 4 traces with added partners")
