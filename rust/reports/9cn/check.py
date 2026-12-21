"""Compare source, sink and switch controls without hiding the original reference."""
import csv
from itertools import product
from pathlib import Path

def read(name, exact):
    with Path(__file__).with_name(name + ".tsv").open() as f:
        rows = list(csv.reader(f, delimiter="\t"))[1:]
    assert [tuple(r[:3]) for r in rows] == list(product(
        ("birthU", "birthP", "loss"), ("1", "17", "123", "832"), ("0", "1e6")))
    assert all(r[3] == "1" and r[7] == "1" for r in rows)
    mismatches = [r[:3] for r in rows if r[8:] != ["-", "-", "1"]]
    assert len(rows) - len(mismatches) == exact, (name, mismatches)
    print(name, exact, "of 24 matched, 24 native splits")
    return rows, mismatches

read("before", 4)
ordered, _ = read("ordered", 11)
release, diff = read("release", 20)
assert all(r[0].startswith("birth") and r[1] == "123" for r in diff)
final, diff = read("state_population", 13)
corrected, _ = read("corrected", 24)
assert diff == [r[:3] for r in final if r[0] == "birthP" or
                (r[0] == "loss" and r[2] == "1e6" and r[1] != "123")]
for a, b in ((ordered, release), (final, corrected)):
    assert all(x[:8] == y[:8] for x, y in zip(a, b))
assert any(int(r[6]) > 0 for r in corrected)
assert all(int(r[4]) > 2 for r in corrected if r[0].startswith("birth"))
