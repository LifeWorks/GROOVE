"""Check serial and rank-local terminal states and the shared-target controls."""
import csv
from collections import defaultdict
from itertools import product
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
MPI = ROOT / "mpi"
BASE = ROOT.parent / "9lv"
SPEC = runpy.run_path(str(BASE / "check.py"))
KEYS = ("first", "case", "label")
CASES = set(product(("syn", "alt"), ("dual", "contest", "adapter"),
                    ("distinct", "shared", "bond", "silent")))


def rows(folder, name):
    with (folder / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in KEYS)


def terminal(row):
    first, case, _ = key(row)
    p, q = int(row["P"]), int(row["Q"])
    active = int(row["step"]) > 0
    assert p == int(active and (first == "syn" or case == "dual"))
    assert q == int(active and (first == "alt" or case == "dual"))
    assert int(row["converted"]) == p + q
    return p, q


def serial(edit):
    records, steps = rows(ROOT, edit), rows(ROOT, edit+"_steps")
    seeds = ("123", "17", "832")
    wanted = set(product(CASES, seeds))
    assert len(records) == 72 and {(key(r), r["seed"]) for r in records} == wanted
    assert len(steps) == 720 and {((key(r), r["seed"]), int(r["step"])) for r in steps} == set(
        product(wanted, range(1, 11)))
    for row in records:
        assert row["edit"] == edit and row["native"] == row["serial"] == "4"
        assert all(row[x] == "44" for x in "parent middle active cut final".split())
        assert all(row[x] == "ok" for x in ("incoming", "return1", "return4"))
        assert all(len(row[x]) == 64 for x in "counts observables xyz last rng centers".split())
    for row in steps:
        assert row["edit"] == edit
        p, q = terminal(row)
        _, case, label = key(row)
        bonds = int(row["bonds"])
        assert bonds in (0, 1) and (not bonds or case == "adapter")
        assert int(row["otherP"]) == q * int(label == "distinct")
        assert int(row["pip2P"]) == p + (q if label in ("shared", "bond") else 0) + (
            bonds if label == "bond" else 0)
    return records, steps


def distributed(edit):
    records, steps = rows(MPI, edit), rows(MPI, edit+"_steps")
    index = {(key(r), r["part"]): r for r in records}
    layouts = SPEC["LAYOUTS"]
    assert len(records) == 216 and set(index) == set(product(CASES, layouts))
    assert len(steps) == 912
    events = defaultdict(list)
    for r in steps:
        assert r["rate"] == edit and r["version"] == "44"
        p, q = terminal(r)
        assert int(r["anchored"]) == 0
        events[key(r), r["part"]].append((int(r["step"]), p, q, int(r["bonds"]), int(r["adapter"])))
    assert events.keys() == index.keys()
    matches = suffixes = 0
    for (item, part), row in index.items():
        grid, threads, start, end = layouts[part]
        assert row["rate"] == edit and row["version"] == "44" and row["grid"] == grid
        assert tuple(int(row[x]) for x in ("threads", "start", "end")) == (threads, start, end)
        hist = events[item, part]
        assert [f[0] for f in hist] == list(range(start, end+1))
        assert hist[0][3] + int(row["associations"]) == hist[-1][3] + int(row["releases"])
        assert int(row["max_bonds"]) == max(f[3] for f in hist)
        assert all(len(row[x]) == 64 for x in SPEC["FIELDS"])
        reference = {"four": "one", "held_many": "held", "advanced": "full"}.get(part)
        if reference:
            assert hist == events[item, reference]
            assert all(row[x] == index[item, reference][x] for x in SPEC["FIELDS"])
            matches += 1
        if part == "tail":
            assert hist == events[item, "full"][4:] and row["cif"] == index[item, "full"]["cif"]
            suffixes += 1
    return len(records), len(steps), matches, suffixes


if __name__ == "__main__":
    for dest, source in ((ROOT, ROOT.parent / "9ls/ci"), (MPI, BASE)):
        for suffix in (".tsv", "_steps.tsv"):
            assert (dest / ("control"+suffix)).read_bytes() == (source / ("slow"+suffix)).read_bytes()
    print("rate", "starts", "steps", "P1", "Q1", "segments", "observations", "matches", "suffixes", sep="\t")
    for rate in ("slow", "stop"):
        starts, frames = serial(rate)
        counts = [sum(int(r[k]) for r in frames if r["step"] == "1") for k in ("P", "Q")]
        print(rate, len(starts), len(frames), *counts, *distributed(rate), sep="\t")
