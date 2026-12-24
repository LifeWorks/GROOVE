"""Keep original and corrected return eligibility comparisons side by side."""
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).parent


def table(file):
    with (here / file).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def keys(rows):
    return [(r["shape"], r["mode"], r["order"], r["contact"], int(r["seed"])) for r in rows]


def passed(row):
    return row["observables"] == "11111" and all(row[k] == "1" for k in
        "labels counts xyz rng native imported returned".split())


if not __debug__:
    raise SystemExit("enable assertions")

before, after = table("mapped.tsv"), table("returns.tsv")
assert table("partial.tsv") == before[:24]
assert keys(before) == keys(after) == list(product(
    ("box", "sphere"), ("coupled", "labeled", "unlabeled"),
    ("ECFR", "RECF", "CFRE"), ("E", "F", "both"), (1, 17, 123, 832)))
assert sum(map(passed, before)) == 186 and all(map(passed, after))
for a, b in zip(before, after):
    assert a["cut"] == b["cut"] and len(b["trace"]) == 11
    assert set(b["trace"]) <= set(".PEF") and b["trace"][0] == "."
    if passed(a):
        assert a == b
print("shape\tmode\truns\told_pass\tnew_pass\treturn\treturn_and_bind\tvisits_E\tvisits_F")
for shape, mode in product(("box", "sphere"), ("coupled", "labeled", "unlabeled")):
    rows = [(a,b) for a,b in zip(before, after) if a["shape"] == shape and a["mode"] == mode]
    traces = [r["trace"] for _,r in rows]
    returned = sum(any(x == "P" and y != "P" for x,y in zip(t,t[1:])) for t in traces)
    joined = sum("PE" in t or "PF" in t for t in traces)
    print(shape, mode, len(rows), sum(passed(a) for a,_ in rows), sum(passed(b) for _,b in rows),
          returned, joined, sum("E" in t for t in traces), sum("F" in t for t in traces), sep="\t")
