"""Verify stored rank histories and counts without executing a simulator."""
import csv
from pathlib import Path
from collections import Counter

ROOT = Path(__file__).resolve().parent
REVISION = "d7c8d7245e41b94c25623f5d24ec7522222f85ba"


def rows(name):
    with (ROOT / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    receipts = rows("receipts")
    assert len(receipts) == 3 and all(r["exit"] == "0" and r["state"] == "F" for r in receipts)
    queue = rows("queue")
    assert len(queue) == 3 and all(r["variables"].startswith("REVISION=" + REVISION + ",") for r in queue)
    total = Counter()
    keys = ["pose", "counts", "labels", "transitions"]
    for face in ("sheet", "catalyst", "substrate"):
        data = rows(face)
        items = {(row["case"], row["mode"]): row for row in data}
        cases = {case for case, mode in items}
        assert len(data) == len(items) == (120 if face == "sheet" else 152)
        assert len(cases) == 20
        for row in data:
            assert row["face"] == face and row["case"].startswith("box-" + face)
            assert int(row["end"]) - int(row["start"]) + 1 == int(row["frames"])
            assert all(row[k] == "0" for k in ("joins", "releases", "cross", "migrated"))
            total.update(frames=int(row["frames"]), reports=int(row["reports"]))
            total[row["mode"]] += int(row["switches"])
        for case in cases:
            pairs = [("fresh", "balanced"), ("native", "text")]
            if face != "sheet" and "mirror" not in case:
                pairs.append(("stock-native", "stock-text"))
            for name, other in pairs:
                a, b = items[case, name], items[case, other]
                assert (a["ranks"], b["ranks"], b["balanced"]) == ("1", "4", "1")
                assert all(a[k] == b[k] for k in keys + ["start", "end", "switches"])
            pause, resume = items[case, "pause"], items[case, "resume"]
            assert (pause["threads"], pause["ranks"], resume["ranks"]) == ("2", "2", "4")
            assert pause["end"] == resume["start"] == "6"
            assert int(pause["switches"]) + int(resume["switches"]) == int(items[case,"text"]["switches"])
    assert [total[k] for k in ("frames", "reports", "fresh", "text", "stock-text")] == [3280, 1212, 53, 12, 16]
    print("Verified 424 segments on 60 decks, 3280 frames and 1212 reports")


if __name__ == "__main__":
    assert __debug__
    main()
