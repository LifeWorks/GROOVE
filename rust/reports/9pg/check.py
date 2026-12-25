"""Read the saved counters and compare equivalent distributed histories."""
import csv
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
ORDERS = run_path(str(BASE.parent/"9pe/check.py"))["ORDERS"]
PARTS = {
    "one": ("1x1x1", 1, 0, 1, "-"),
    "four": ("2x2x1", 1, 0, 1, "-"),
    "middle": ("1x1x2", 2, 1, 1, "middle"),
    "held": ("1x1x1", 1, 1, 3, "middle"),
    "held_many": ("2x1x2", 1, 1, 3, "middle"),
    "go": ("1x3x1", 1, 1, 1, "middle+active"),
    "full": ("1x1x1", 1, 1, 10, "middle+active"),
    "advanced": ("2x1x2", 1, 1, 10, "middle+active"),
    "tail": ("1x3x1", 1, 5, 10, "middle+active"),
}
EQUAL = {"four": "one", "held_many": "held", "advanced": "full"}
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()


def read(name):
    with (BASE/(name+".tsv")).open() as file:
        return list(csv.DictReader(file, delimiter="\t"))


def check(rate):
    starts = list(product(ORDERS, ("distinct", "shared", "silent"), ("first", "both")))
    segments = read(rate)
    events = read(rate+"_events")
    expected = [(*entry, part) for entry, part in product(starts, PARTS)]
    assert [(r["order"], r["label"], r["catalyst"], r["part"]) for r in segments] == expected
    assert [(r["order"], r["label"], r["catalyst"], r["part"], int(r["step"])) for r in events] == [
        (*k, t) for k in expected for t in range(PARTS[k[3]][2], PARTS[k[3]][3]+1)]
    for row in segments+events:
        assert row["rate"] == rate and row["version"] == "44"
    digests = {}
    for key, row in zip(expected, segments):
        order, label, alignment, part = key
        assert (row["grid"], int(row["threads"]), int(row["start"]), int(row["end"]), row["edits"]) == PARTS[part]
        hashes = tuple(row[k] for k in FIELDS)
        assert all(len(h) == 64 or h == "-" for h in hashes)
        assert hashes[0] != "-" and hashes[2] != "-" and hashes[4] != "-"
        digests[key] = hashes
        if part in EQUAL:
            assert hashes == digests[order, label, alignment, EQUAL[part]]
    first = second = idle = 0
    for row in events:
        order, label, step = row["order"], row["label"], int(row["step"])
        after = order
        if step:
            after = ("P"+order[1:] if row["catalyst"] == "first"
                     else order.replace("U", "P", 1).replace("Q", "P", 1))
        assert row["states"] == after
        sizes = [after.count(s) for s in "UPQ"]
        a, b = order.count("U")-sizes[0], order.count("Q")-sizes[2]
        assert [int(row[k]) for k in "U P Q first second pip2P otherP".split()] == [
            *sizes, a, b, a+b*(label == "shared"), b*(label == "distinct")]
        if row["part"] == "full" and step == 10:
            first += a
            second += b
            idle += int(a+b == 0)
    assert (first, second, idle) == (21, 21, 3)
    print(rate, len(starts), len(segments), len(events), len(starts)*len(EQUAL), first, second, idle,
          sum(int(r["migrated"]) for r in segments), sep="\t")
    return digests


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("edit\tstarts\tsegments\tframes\tequal_paths\tU_to_P\tQ_to_P\tunchanged\tmigrations")
    stop = check("stop")
    slow = check("slow")
    for k in stop:
        if k[3] not in ("held", "held_many"):
            assert stop[k] == slow[k]
