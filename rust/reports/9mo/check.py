"""Check the two-step cases and preserve the original exact verdicts."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
KEY = "first label seed gap".split()


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in KEY)


def check(folder, rate, original):
    table = rows(folder/(rate+".tsv"))
    steps = rows(folder/(rate+"_steps.tsv"))
    expected = set(product(("syn", "alt"), ("distinct", "shared", "silent"),
                           ("123", "17", "832"), ("1.005", "1.5")))
    assert len(table) == 36 and set(map(key, table)) == expected
    assert len(steps) == 360 and {(key(r), int(r["step"])) for r in steps} == set(
        product(expected, range(1, 11)))
    last = {}
    for row in steps:
        first, label, seed, gap = key(row)
        p, q, done, a, b = (int(row[k]) for k in ("P", "Q", "second", "pip2P", "otherP"))
        assert row["edit"] == rate and p+q == 1 and done == (q if first == "syn" else p)
        assert last.get(key(row), 0) <= done <= 1
        if row["step"] == "1":
            assert done == 0
        last[key(row)] = done
        syn, alt = (1, done) if first == "syn" else (done, 1)
        assert (a, b) == (syn+alt*(label == "shared"), alt*(label == "distinct"))
    for row in table:
        assert int(row["second"]) == last[key(row)] and row["edit"] == rate
        assert row["return1"] == row["return4"] == "ok"
        assert row["native"] == row["serial"] == "4"
        outcome = "trajectory.xyz" if original and row["seed"] != "123" and row["gap"] == "1.005" else "ok"
        assert row["incoming"] == row["incoming2"] == outcome, key(row)
    assert sum(last.values()) == 24
    print(rate, len(table), len(steps), sum(last.values()), 2*len(table),
          sum(row[k] == "ok" for row in table for k in ("incoming", "incoming2")), sep="\t")


if __name__ == "__main__":
    print("rate\tstarts\tsteps\tsecond\treturns\texact_imports")
    for edit in ("slow", "stop"):
        check(ROOT, edit, True)
