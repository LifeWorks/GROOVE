"""Reconcile the close and unmodified starts and their three stock returns."""
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent


def table(file):
    with (root/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return tuple(r[k] for k in ("order", "seed", "variant"))


cases = table("contacts.tsv")
branches = table("returns.tsv")
orders = ("BCDA", "ADCB")
variants = ("free", "contact")
seeds = ("1", "2", "7", "17", "123", "832")
expected = list(product(orders, seeds, variants))
assert list(map(key, cases)) == expected
assert [(key(r), r["branch"]) for r in branches] == list(product(expected, ("held", "released", "resumed")))
print("order\tvariant\tstarts\tCT\tDJ\tnative\tserial\tstock\ttransfers")
for order, variant in product(orders, variants):
    rows = [r for r in cases if key(r)[::2] == (order, variant)]
    returns = [r for r in branches if key(r)[::2] == (order, variant)]
    for r in rows:
        for pair in ("CT", "DJ"):
            gap = float(r[pair+"_nm"])
            assert (1.007 <= gap <= 1.009) == (variant == "contact")
            assert int(r[pair]) == (variant == "contact")
    cuts = ("base", "added", "joined", "pause", "loose")
    comparisons = [sum(r[p+t] == "ok" for r in rows for t in cuts) for p in ("n", "s")]
    assert comparisons == [30, 30]
    assert all(r["return"] == "ok" for r in returns)
    assert all(int(r["changes"]) == 0 for r in returns if r["branch"] != "resumed")
    print(order, variant, len(rows), *(sum(int(r[k]) for r in rows) for k in ("CT", "DJ")),
          *comparisons, len(returns), sum(int(r["changes"]) for r in returns), sep="\t")
