"""Check both schedules and the successful prefix before the sweep change."""
import csv
import itertools
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SETS = ("syn alt", "dual contest adapter", "distinct shared bond", "123 17 832")
KEYS = set(itertools.product(*(values.split() for values in SETS)))


def rows(folder, name):
    with (folder / f"{name}.tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[col] for col in ("first", "case", "label", "seed"))


def check(edit):
    histories, steps = [
        rows(ROOT / "ci", edit + suffix) for suffix in ("", "_steps")
    ]
    assert len(histories) == 54 and {key(r) for r in histories} == KEYS
    assert len(steps) == 540
    for data, suffix, count in ((histories, "", 9), (steps, "_steps", 90)):
        prefix = rows(ROOT.parent / "9lr", edit + suffix)
        assert len(prefix) == count and data[:count] == prefix
    for row in histories:
        assert row["edit"] == edit and float(row["floor_lift_nm"]) == 0
        assert all(row[name] == "44" for name in "parent middle active cut final".split())
        assert row["native"] == row["serial"] == "4"
        assert all(row[name] == "ok" for name in ("incoming", "return1", "return4"))
        assert all(len(row[name]) == 64 for name in "counts observables xyz last rng centers".split())
    assert {(key(r), int(r["step"])) for r in steps} == set(itertools.product(KEYS, range(1, 11)))
    for row in steps:
        first, case, label, _ = key(row)
        total = int(row["converted"])
        bonds = int(row["bonds"])
        assert row["edit"] == edit and total == (2 if case == "dual" else 1)
        assert bonds in (0, 1)
        if case != "adapter" or row["step"] in ("1", "10"):
            assert bonds == int(case == "adapter" and row["step"] == "1")
        other = int(label == "distinct" and (case == "dual" or first == "alt"))
        assert int(row["otherP"]) == other
        assert int(row["pip2P"]) == total - other + (bonds if label == "bond" else 0)
    for case in ("dual", "contest", "adapter"):
        selected = [r for r in steps if r["case"] == case]
        values = [sum(int(r[k]) for r in selected if r["step"] == step)
                  for step in ("1", "10") for k in ("converted", "bonds")]
        print(edit, case, len(selected) // 10, len(selected), *values, sep="\t")


if __name__ == "__main__":
    print("edit\tcase\tstarts\tsteps\tchanges1\tbonds1\tchanges10\tbonds10")
    for schedule in ("slow", "stop"):
        check(schedule)
