"""Verify the recorded checkpoint comparisons and retained initial failures."""
from collections import defaultdict
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()
EVENTS = "regions associations cross releases migrated migrated_linked replays rounds bytes".split()
LAYOUTS = dict(
    one=("1x1x1", 1, 0, 1), four=("2x2x1", 1, 0, 1), hold=("1x1x2", 2, 1, 1),
    batch1=("1x3x1", 1, 1, 1), batch2=("2x1x1", 1, 1, 1), ready=("1x2x1", 2, 1, 1),
    full=("1x1x1", 1, 1, 10), advanced=("2x1x2", 1, 1, 10), tail=("1x3x1", 1, 5, 10),
    held=("1x1x1", 1, 1, 3), held_many=("2x2x1", 1, 1, 3), insert=("1x1x2", 2, 3, 3),
    late=("1x1x1", 1, 3, 10), delayed=("1x2x2", 1, 3, 10))
CONTROLS = dict(four="one", held_many="held", advanced="full", delayed="late")


def rows(name):
    before = (ROOT.parent / "9lz" / name).read_bytes()
    after = ROOT / "review" / name
    assert len(before.splitlines()) > 1 and after.read_bytes().startswith(before)
    with after.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in "case batch label part".split())


def verify(edit):
    data = rows(edit+".tsv")
    states = rows(edit+"_steps.tsv")
    segments = {key(r): r for r in data}
    frames = defaultdict(list)
    assert len(segments) == len(data) == 405 and len(states) == 1695
    assert all(r["edit"] == edit for r in data + states)
    for row in states:
        values = tuple(int(row[k]) for k in "step converted anchored bonds adapter".split())
        t, converted, anchored, bonds, adapter = values
        assert 0 <= anchored <= bonds and 0 <= adapter <= bonds
        assert row["pip2P"] != "-" if t else row["pip2P"] == "-"
        frames[key(row)].append((*values, row["pip2P"], row["altP"], row["thirdP"]))
    assert frames.keys() == segments.keys()
    for batch in ("together", "split"):
        split = batch == "split"
        parts = set(LAYOUTS) if split else set(LAYOUTS)-{"batch2"}
        starts = list(product(("switch", "plane", "survive", "side", "release"),
                              (batch,), ("distinct", "shared", "silent")))
        edits = "middle+batch1" + ("+batch2" if split else "")
        for start in starts:
            for part in parts:
                row = segments[(*start, part)]
                grid, threads, first, last = LAYOUTS[part]
                assert row["grid"] == grid and int(row["threads"]) == threads
                assert int(row["start"]) == first and int(row["end"]) == last
                history = {"one": "-", "four": "-", "hold": "middle", "held": "middle",
                           "held_many": "middle", "batch1": "middle+batch1",
                           "batch2": edits, "insert": edits}.get(part, edits+"+active")
                assert row["edits"] == history
                count = 4 if "batch" not in history else 5 if split and part == "batch1" else 6
                assert int(row["population"]) == count
                steps = frames[(*start, part)]
                assert [s[0] for s in steps] == list(range(first, last+1))
                assert steps[0][3]+int(row["associations"]) == steps[-1][3]+int(row["releases"])
                assert int(row["max_bonds"]) == max(s[3] for s in steps)
                assert 0 <= int(row["cross"]) <= int(row["associations"])
                for step in steps:
                    for position, required in ((6, 5), (7, 6)):
                        assert (step[position] != "-") == (start[2] == "distinct" and count >= required)
                if first == last:
                    assert all(int(row[k]) == 0 for k in EVENTS)
                    reference = "held" if first == 3 else "one"
                    assert steps[0][:6] == frames[(*start, reference)][-1][:6]
                    assert all(v in ("-", "0") for v in steps[0][6:])
                assert all(len(row[k]) == 64 for k in FIELDS)
                if part in CONTROLS:
                    ref = (*start, CONTROLS[part])
                    assert steps == frames[ref] and all(row[k] == segments[ref][k] for k in FIELDS)
                if part == "tail":
                    assert steps == frames[(*start, "full")][4:]
                    assert row["cif"] == segments[(*start, "full")]["cif"]
        selected = [r for r in data if r["batch"] == batch]
        advancing = [r for r in selected if r["part"] in ("advanced", "delayed")]
        print(edit, batch, len(starts), len(selected), sum(len(frames[key(r)]) for r in selected),
              sum(int(r["empty"]) for r in selected), *(sum(int(r[k]) for r in advancing)
              for k in ("associations", "cross", "releases", "migrated_linked")), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    print("edit\tbatch\tstarts\tsegments\tframes\tempty\tassociations\tcross\treleases\tmigrated_linked")
    for schedule in ("slow", "stop"):
        verify(schedule)
