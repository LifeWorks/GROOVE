"""Compare rigid origin outputs per layout and per input format."""
import csv
from itertools import product
from pathlib import Path
import re

BASE = Path(__file__).resolve().parent
CASES = ("trimer", "mobile", "hex", "arms", "shared", "stateful", "sphere")
FORMATS = ("native", "text")
LAYOUT = {"one": ("1x1x1", "1"), "four": ("2x2x1", "1"), "tail": ("1x2x1", "2")}
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()


def read(base, name):
    with (base/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["case"], int(row["cut"]), row["mode"], row["part"]


def verify(base, origins):
    parts = read(base, "rigid_origins")
    steps = read(base, "origin_steps")
    expected = [(*origin, label) for origin in origins for label in LAYOUT]
    assert list(map(key, parts)) == expected
    expected_steps = [(k, t) for k in expected for t in range(5 if k[-1] == "tail" else k[1], 11)]
    assert [(key(r), int(r["step"])) for r in steps] == expected_steps
    frames = {(key(r), int(r["step"])): r for r in steps}
    summary, bonds = {}, {}
    for k, row in zip(expected, parts):
        name, cut, mode, part = k
        assert (row["grid"], row["threads"]) == LAYOUT[part]
        start = 5 if part == "tail" else cut
        assert (int(row["start"]), int(row["end"])) == (start, 10)
        assert (int(row["positions"]) > 0) == (part != "tail")
        assert 0 <= float(row["error"]) <= 5.01e-7
        hashes = [row[f] for f in FIELDS]
        assert all(re.fullmatch("[0-9a-f]{64}", h) or (h == "-" and f == "observables")
                   for f, h in zip(FIELDS, hashes))
        summary[k] = hashes
        one = name, cut, mode, "one"
        if part == "four":
            assert summary[one] == hashes
        if part == "tail":
            assert summary[one][-1] == hashes[-1]
        events = [frames[k, t] for t in range(start, 11)]
        for col, field in (("formed", "associations"), ("broken", "releases"), ("migrated", "migrated")):
            assert sum(int(r[col]) for r in events) == int(row[field]) and events[0][col] == "0"
        assert max(int(r["bonds"]) for r in events) == int(row["max_bonds"])
        for t, r in enumerate(events, start):
            direct = frames[one, t]
            assert all(r[j] == direct[j] for j in ("bonds", "particles"))
            if t > start:
                assert all(r[j] == direct[j] for j in ("formed", "broken"))
                assert int(frames[k, t-1]["bonds"])+int(r["formed"])-int(r["broken"]) == int(r["bonds"])
        bonds[k] = int(events[0]["bonds"])
    return parts, summary, bonds


def report(base, cases, cuts):
    parts, summary, bonds = verify(base, list(product(cases, cuts, FORMATS)))
    print("case\tcut\tsegments\tframes\tpositions\tbonds\tformed\tbroken\tmigrations\tformat_differences")
    for name, cut in product(cases, cuts):
        rows = [row for row in parts if key(row)[:2] == (name, cut)]
        native, text = [(name, cut, mode, "one") for mode in FORMATS]
        assert bonds[native] == bonds[text]
        diffs = [field for field, a, b in zip(FIELDS, summary[native], summary[text]) if a != b]
        assert key(rows[0]) == native
        row = rows[0]
        print(name, cut, len(rows), sum(11-int(r["start"]) for r in rows),
              row["positions"], bonds[native], row["associations"], row["releases"],
              sum(int(r["migrated"]) for r in rows), ",".join(diffs) or "-", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    report(BASE, CASES, (1, 4))
