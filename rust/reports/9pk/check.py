"""Independently count population changes from the saved live ID sets."""
from csv import DictReader
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
SEEDS, CUTS = (1, 17, 123), (1, 3, 6)
CASES = ("renew", "partial", "immigrate", "empty")
LAYOUTS = dict(one=(1, 1), four=(4, 1), text=(2, 2), same=(4, 1), changed=(2, 2))


def read(name, field, convert):
    records = {}
    with (HERE / (name + ".tsv")).open() as f:
        for row in DictReader(f, delimiter="\t"):
            key = row["case"], int(row["seed"]), int(row["cut"]), convert(row[field])
            assert key not in records
            records[key] = row
    return records


def numbers(s):
    return [] if s == "-" else [int(x) for x in s.split(",")]


def check():
    runs = read("origins", "part", str)
    steps = read("populations", "step", int)
    print("case\tstarts\tsegments\tframes\tpopulation_rows\tbirths\tremovals\tfinal_live_sum")
    for case in CASES:
        frames = births = removals = final = rows = 0
        for seed, k in product(SEEDS, CUTS):
            hashes = {}
            for part, layout in LAYOUTS.items():
                r = runs.pop((case, seed, k, part))
                start = k if part in ("one", "four", "text") else (8 + k) // 2
                assert (int(r["ranks"]), int(r["threads"])) == layout
                assert (int(r["start"]), int(r["end"]), int(r["frames"])) == (start, 8, 9 - start)
                frames += int(r["frames"])
                current = tuple(r[c] for c in ("poses", "counts", "observations"))
                assert all(len(h) == 64 and int(h, 16) for h in current)
                assert hashes.setdefault(start, current) == current
            for t in range(k, 9):
                r = steps.pop((case, seed, k, t))
                rows += 1
                live, cursor, born, died = (int(r[x]) for x in ("live", "next_id", "born", "removed"))
                ids = set(numbers(r["ids"]))
                assert sorted(ids) == numbers(r["ids"]) and live == len(ids)
                assert ids <= set(range(cursor))
                if t == k:
                    assert born == died == 0
                else:
                    assert cursor >= previous and ids - old == set(range(previous, cursor))
                    assert (born, died) == (cursor - previous, len(old - ids))
                births += born
                removals += died
                old, previous = ids, cursor
                if case in ("renew", "partial"):
                    assert set(range(4)) <= ids and cursor >= 20
                    high = len(ids & set(range(4, 8)))
                    copies = [4, high, live - high - 4]
                    if case == "renew":
                        assert cursor == 20 + 4 * t
                        assert ids == set(range(4)) | set(range(cursor - 4, cursor))
                        labels = [4, 4]
                    else:
                        labels = [8 - (cursor - live), cursor - 8]
                elif case == "immigrate":
                    assert cursor >= 3
                    copies = labels = [live]
                else:
                    assert (cursor, live) == (3, 0)
                    copies, labels = [0, 0, 0], [0]
                assert copies == numbers(r["copies"]) and labels == numbers(r["observations"])
            final += live
        starts = len(SEEDS) * len(CUTS)
        print(case, starts, starts * len(LAYOUTS), frames, rows, births, removals, final, sep="\t")
    assert not runs and not steps


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
