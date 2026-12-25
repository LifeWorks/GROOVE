"""Recheck the complete set of edit prefixes and serial exchanges."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = ("switch", "plane", "survive", "side", "release")
FIELDS = ("counts", "observables", "xyz", "last", "rng", "centers")


def verify(edit):
    expected = set(product(CASES, ("123", "17"), ("together", "split"), ("distinct", "shared", "silent")))
    pairs = {}
    with (ROOT/f"{edit}.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for row in rows:
        assert row["edit"] == edit
        case, seed, batch, labels = key = tuple(row[k] for k in ("case", "seed", "batch", "labels"))
        expected.remove(key)
        pending = case == "survive" and edit == "slow"
        layout = "49" if pending else "19"
        n = 5 + int(batch == "split")
        assert int(row["serial"]) == int(row["native"]) == n
        assert row["prefixes"].split(",") == ["19", layout] + ["44-"+layout]*(n-3)
        assert row["initial"] == row["final"] == str(int(case == "switch"))
        assert all(row[k] == "ok" for k in ("incoming", "return1", "return4"))
        digests = tuple(row[k] for k in FIELDS)
        assert all(len(d) == 64 for d in digests)
        pairs.setdefault((case, seed, labels), []).append(digests)
    assert not expected
    for case in CASES:
        selected = [r for r in rows if r["case"] == case]
        same = sum(a == b for (c, _, _), (a, b) in pairs.items() if c == case)
        print(edit, case, len(selected), sum(int(r["native"]) for r in selected),
              sum(int(r["serial"]) for r in selected), sum("44-49" in r["prefixes"] for r in selected),
              len(selected), 2*len(selected), same, sep="\t")


if __name__ == "__main__":
    print("edit\tcase\tstarts\tnative\tserial\tpending\tincoming\treturns\tidentical_batches")
    for mode in ("slow", "stop"):
        verify(mode)
