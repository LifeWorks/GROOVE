"""Verify the grid, trajectories and exchange outcomes without rerunning PBS."""
import csv
import itertools
from pathlib import Path
import sys

path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("transfer.tsv")
expected = {(axis, rate, gap, seed, start)
            for axis, rate, gap, seed in itertools.product(
                "yz", ("1e7", "1e9"), ("4", "4.5", "6"), "1 2 7 17 123 832".split())
            for start in (("middle",) if gap == "4" else ("middle", "A", "R"))}
changes = []
with path.open() as table:
    for row in csv.DictReader(table, delimiter="\t"):
        key = tuple(row[k] for k in "axis rate gap seed start".split())
        expected.remove(key)
        trace = row["rust"]
        assert trace == row["cpp"] and len(trace) == 11 and trace.startswith("."), key
        assert set(trace) <= set("AR.") and "AR" not in trace and "RA" not in trace, key
        assert row["xyz"] == row["rng"] == "-", key
        assert row["native"] == row["from_cpp"] == row["to_cpp"] == "1", key
        bound = trace.replace(".", "")
        count = sum(a != b for a, b in zip(bound, bound[1:]))
        assert count == int(row["switches"]), key
        if count:
            assert float(row["shift"]) >= float(row["gap"]) - 4 - 1e-6, key
            changes.append(key)
        else:
            assert float(row["shift"]) == 0, key
assert not expected
assert len(changes) == 8 and {c[2] for c in changes} == {"4", "4.5", "6"}
print("168 traces, 168 native splits, 336 serial exchanges, 8 track changes")
