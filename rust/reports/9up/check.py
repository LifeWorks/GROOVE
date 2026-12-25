"""Reconcile serial resident bonds with merged distributed segments."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent
modes = ("joint", "outer", "inner", "linked")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def serial():
    rows = read(root.parent/"9uo/returns.tsv")
    history = read(root.parent/"9uo/history.tsv")
    seeds = ("1","2","7","17","123","832")
    unique = set(product(("old","new","cross"), modes, seeds))
    assert len(rows) == len(unique) and len(history) == len(rows)*11
    for i,row in enumerate(rows):
        key = scene,mode,seed = row["scene"], row["mode"], row["seed"]
        unique.remove(key)
        fields = list(row)[7:24]
        assert len(fields) == 17 and all(row[k] == "ok" for k in fields)
        assert int(row["before"]) == 2*(scene == "old")
        assert int(row["step3"]) == 2*(scene != "cross")
        assert int(row["step6"]) == 0
        series = history[i*11:(i+1)*11]
        for t,r in enumerate(series):
            assert (r["scene"],r["mode"],r["seed"]) == key and int(r["step"]) == t
            slots = r["kinds"]
            assert len(slots) == 6
            for j,c in enumerate("IBCODA"):
                assert slots[j] in (c, dict(zip("ABCDIO","BADC" + ("OI" if mode == "linked" else "IO")))[c])
                if j in (0,3) and 4 <= t <= 6:
                    assert slots[j] == series[3]["kinds"][j]
        yield ("serial", *key, row["step3"], row["step3"], row["step10"], "-", "-")


def distributed():
    parts = ("one","four","half","both","begin","split","stop","quiet","held_many","open",
             "direct","advanced","tail")
    names = ("old","seam","new","across","cross")
    rows = read(root/"segments.tsv")
    segments = {(r["case"],r["mode"],r["part"]): r for r in rows}
    assert len(rows) == len(segments) and set(segments) == set(product(names,modes,parts))
    events = read(root/"transfers.tsv")
    counts = Counter((r["case"],r["mode"],r["part"]) for r in events)
    assert set(counts) <= set(segments)
    for key, row in segments.items():
        assert int(row["changes_wall"]) == counts[key]
    for case,mode in product(names,modes):
        def part(label):
            return segments[case,mode,label]
        for a,b in (("one","four"), ("begin","split"), ("quiet","held_many"), ("direct","advanced")):
            for f in ("associations","releases","changes_wall",*list(rows[0])[-9:]):
                assert part(a)[f] == part(b)[f]
        for same in ("half","both","stop","open"):
            assert int(part(same)["start"]) == int(part(same)["end"])
            assert not any(int(part(same)[k]) for k in ("associations","releases","changes_wall"))
        formed = sum(int(part(k)["associations"]) for k in ("one","begin"))
        assert int(part("quiet")["releases"]) == formed == 2*(case != "cross")
        assert int(part("open")["bonds"]) == 0
        def moving(field):
            return sum(int(part(k)[field]) for k in ("four","split","held_many","advanced"))
        assert moving("cross") == 2*(case in ("seam","across"))
        yield ("mpi",case,mode,"123",formed,formed,part("direct")["bonds"],moving("cross"),moving("migrated_linked"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("engine\tscene\tmode\tseed\tformed\treleased\treformed\tcross\tlinked_migrations")
    for row in (*serial(), *distributed()):
        print(*row, sep="\t")
