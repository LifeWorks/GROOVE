"""Check the retained MPI comparisons, including both failed prefixes."""
import csv
from pathlib import Path
import re

root = Path(__file__).resolve().parent


def load(file):
    with (root / file).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def check():
    receipts = load("receipts.tsv")
    assert [(r["job"], r["state"], r["exit"]) for r in receipts] == [
        ("333967", "F", "1"), ("334139", "F", "1"), ("334787", "F", "0")]
    assert "('hex', 'four', 'cif')" in (root / "333967.log.txt").read_text()
    assert "without transition tables" in (root / "334139.shared.log.txt").read_text()
    assert (root / "334787.log.txt").read_text().endswith("35 matched segments\nexit=0\n")
    rows = load("assemblies.tsv")
    assert len(rows) == 35
    for filename, n in [("original.tsv", 11), ("ordered.tsv", 20)]:
        original = load(filename)
        assert len(original) == n
        for before, now in zip(original, rows):
            for key, value in before.items():
                if key != "cif" or filename != "original.tsv":
                    assert now[key] == value, (filename, now["case"], now["run"], key)
    keys = "poses actions counts histogram observables cif transitions".split()
    fields = "associations cross releases migrated migrated_linked replays".split()
    totals = dict.fromkeys(fields, 0)
    for i, name in enumerate("trimer mobile hex arms shared stateful sphere".split()):
        group = rows[5 * i:5 * i + 5]
        end = 64 if name == "mobile" else 10
        cut = end // 2
        assert [(r["run"], int(r["ranks"]), int(r["threads"]), int(r["start"]), int(r["end"]))
                for r in group] == [
                    ("one", 1, 1, 0, end), ("four", 4, 1, 0, end),
                    ("split", 2, 2, 0, cut), ("rest", 4, 1, cut, end), ("back", 1, 1, cut, end)]
        for row in group:
            assert row["case"] == name
            assert all(re.fullmatch("[0-9a-f]{64}", row[k]) for k in keys)
            assert (int(row["bytes"]) == 0) == (row["ranks"] == "1")
        one, four, split, rest, back = group
        for k in keys:
            assert one[k] == four[k] and rest[k] == back[k]
        for k in ("associations", "releases"):
            assert int(one[k]) == int(four[k]) == int(split[k]) + int(rest[k])
        assert rest["cif"] == one["cif"]
        for k in fields:
            totals[k] += int(four[k])
    assert list(totals.values()) == [28, 25, 27, 83, 43, 0]
    print("35 segments, 11 and 20 retained controls,", totals)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
