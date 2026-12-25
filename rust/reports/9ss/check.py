"""Reconcile imported histories and placements from the two rank probes."""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def rows(name):
    with (ROOT / (name + ".tsv")).open() as data:
        return list(csv.DictReader(data, delimiter="\t"))


def main():
    receipts = rows("receipts")
    assert len(receipts) == 2
    assert all(r["state"] == "F" and r["exit"] == "0" for r in receipts)
    assert all(r["variables"].startswith("REVISION=39a71a6460f9342e3e03c3cb5aa1941bd0661915,")
               for r in rows("queue"))
    records = rows("box") + rows("sphere")
    cases = {r["case"] for r in records}
    index = {(r["case"], r["stage"], r["mode"]): r for r in records}
    assert len(records) == len(index) == 192 and len(cases) == 24
    layouts = dict(native=(3, 10, 1, 1), text=(3, 10, 4, 1), pause=(3, 6, 2, 2), resume=(6, 10, 4, 1))
    for case in cases:
        for label, expected in layouts.items():
            a, b = (index[case, stage, label] for stage in ["9rq", "9rw"])
            assert all(a[k] == b[k] for k in a if k not in ("stage", "labels"))
            assert a["labels"] != b["labels"]
            assert tuple(int(a[k]) for k in ("start", "end", "ranks", "threads")) == expected
            for row in (a, b):
                full = index[case, row["stage"], "native"]
                if label == "text":
                    assert all(row[k] == full[k] for k in ("pose", "counts", "labels", "transitions"))
                if label == "resume":
                    part = index[case, row["stage"], "pause"]
                    for field in ("switches", "joins", "releases"):
                        assert int(row[field]) + int(part[field]) == int(full[field])
    full = [index[case, "9rw", "text"] for case in cases]
    assert [sum(int(r[k]) for r in full) for k in ("switches", "joins", "releases", "cross", "migrated")] == [2, 12, 21, 8, 38]
    assert [sum(int(r[k]) for r in records) for k in ("frames", "reports")] == [1200, 528]
    print("Verified 24 original cuts across 192 segments, 1200 frames and 528 reports")


if __name__ == "__main__":
    assert __debug__
    main()
