"""Check all recorded segments after merging real MPI plane runs."""
from collections import defaultdict
import csv
import itertools
from pathlib import Path

ROOT = Path(__file__).resolve().parent
LAYOUTS = {
    "one": ("1x1x1", 1, 0, 1), "four": ("2x2x1", 1, 0, 1),
    "middle": ("1x1x2", 2, 1, 1), "held": ("1x1x1", 1, 1, 3),
    "held_many": ("2x1x2", 1, 1, 3), "go": ("1x3x1", 1, 1, 1),
    "full": ("1x1x1", 1, 1, 10), "advanced": ("2x1x2", 1, 1, 10),
    "tail": ("1x3x1", 1, 5, 10),
}
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()
EVENTS = "associations cross releases migrated migrated_linked replays".split()


def rows(name):
    with (ROOT / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("version", "case", "first", "label", "part"))


def verify(rate):
    data, samples = rows(rate), rows(rate+"_steps")
    segments = {key(row): row for row in data}
    expected = {(v, name, "-", "-") for v, cases in (
        ("9", "fast-mem fast-memcycle"), ("16", "small_plane_held small_chain_cycle small_survive"),
        ("19", "switch plane survive")) for name in cases.split()}
    expected.update(itertools.product(("44",), ("dual", "contest", "adapter"),
                                      ("syn", "alt"), ("distinct", "bond")))
    assert len(data) == len(segments) == 180 and len(samples) == 760
    assert set(segments) == {(*item, name) for item in expected for name in LAYOUTS}
    frames = defaultdict(list)
    for row in samples:
        assert row["rate"] == rate
        frame = tuple(int(row[k]) for k in "step converted anchored bonds adapter".split())
        t, changed, anchored, bonds, adapter = frame
        assert 0 <= anchored <= bonds and 0 <= adapter <= bonds
        if row["version"] == "44" and t:
            assert changed == (2 if row["case"] == "dual" else 1)
            if t == 1:
                assert bonds == adapter == int(row["case"] == "adapter")
        frames[key(row)].append(frame)
    assert frames.keys() == segments.keys()
    for (*params, part), row in segments.items():
        assert row["rate"] == rate
        grid, threads, first, last = LAYOUTS[part]
        assert row["grid"] == grid and int(row["threads"]) == threads
        assert (int(row["start"]), int(row["end"])) == (first, last)
        edits = "-" if first == 0 else "middle" if part in ("held", "held_many", "middle") else "middle+active"
        assert row["edits"] == edits
        trajectory = frames[(*params, part)]
        assert [f[0] for f in trajectory] == list(range(first, last+1))
        assert trajectory[0][3]+int(row["associations"]) == trajectory[-1][3]+int(row["releases"])
        assert max(f[3] for f in trajectory) == int(row["max_bonds"])
        assert int(row["cross"]) <= int(row["associations"])
        if first == last:
            assert all(int(row[k]) == 0 for k in EVENTS)
        for k in FIELDS:
            assert len(row[k]) == 64 or (k == "observables" and row[k] == "-" and row["version"] == "9")
        reference = {"four": "one", "held_many": "held", "advanced": "full"}.get(part)
        if reference:
            assert all(row[k] == segments[(*params, reference)][k] for k in FIELDS)
            assert trajectory == frames[(*params, reference)]
        if part == "tail":
            assert trajectory == frames[(*params, "full")][4:]
            assert row["cif"] == segments[(*params, "full")]["cif"]
    for part in LAYOUTS:
        chosen = [r for r in data if r["part"] == part]
        totals = [sum(int(r[k]) for r in chosen) for k in EVENTS]
        if part == "four":
            assert totals[:2] == [10, 9] and totals[4] > 0
        print(rate, part, len(chosen), *totals, sep="\t")


if __name__ == "__main__":
    print("rate", "part", "starts", *EVENTS, sep="\t")
    for schedule in ("slow", "stop"):
        verify(schedule)
