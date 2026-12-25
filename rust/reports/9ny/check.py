"""Reconstruct each directional count from the ten observed labels per ID."""
from collections import Counter, defaultdict
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("setup", "first", "seed"))


def summarize(folder, batch):
    records = table(folder/"batches.tsv")
    history = table(folder/"history.tsv")
    cases = list(product(("BCDA", "ADCB", "cross", "close"), ("residents", "passage"),
                         ("1", "2", "7", "17", "123", "832")))
    assert list(map(key, records)) == cases and len(history) == 480
    tags = "parent off first both active three paused six".split()
    totals = defaultdict(Counter)
    allowed = dict(zip("ABCDEFIOJT", "BADCFEIOJT"))
    for i, row in enumerate(records):
        setup, first, seed = key(row)
        previous = row["parent_order"]
        assert previous == (setup if len(setup) == 4 else "IBCODA")
        before = len(previous)
        extra = ("JT"+batch if first == "residents" else batch+"JT")
        assert row["new_order"] == previous+extra
        assert all(row["bonds_"+tag] == row["bonds_parent"] for tag in tags[1:5])
        assert row["bonds_three"] == row["bonds_paused"]
        current = Counter()
        for t, entry in enumerate(history[10*i:10*i+10], 1):
            assert key(entry) == key(row) and int(entry["step"]) == t
            kinds = entry["kinds"]
            assert len(kinds) == len(previous)+len(extra)*(t == 1)
            if t == 1:
                assert kinds[before:] == extra
                assert all(a == b or allowed[a] == b for a, b in zip(previous, kinds))
            else:
                for a, b in zip(previous, kinds):
                    if a != b:
                        assert a in "ABCDEF" and b == allowed[a] and (a not in "EF" or t <= 3)
                        current[a] += 1
            previous = kinds
        assert all(current[k] == int(row[k]) for k in "ABCDEF")
        current["starts"] = 1
        current["held"] = int(row["bonds_parent"])
        for prefix in "ns":
            for tag in tags:
                current[prefix] += int(row[prefix+tag] == "ok")
        assert (row["original"] == "resident") == (before == 6)
        current["original"] = int(row["original"] == "ok")
        current["return"] = sum(row[tag] == "ok" for tag in ("back3", "back6"))
        totals[setup, first].update(current)
    columns = "starts held A B C D E F n s original return".split()
    print("setup", "first", *columns, sep="\t")
    for ids, values in totals.items():
        print(*ids, *(values[c] for c in columns), sep="\t")


if __name__ == "__main__":
    summarize(root, "FF")
