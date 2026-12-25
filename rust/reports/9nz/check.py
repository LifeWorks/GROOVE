"""Check rank comparisons and recount transfers without duplicate continuations."""
from collections import Counter, defaultdict
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def summarize(folder, copies):
    records = read(folder / "passage_batches.tsv")
    groups = list(product(("cross", "seam", "close"), ("residents", "passage")))
    parts = "one four stop half both open full split pause direct advanced tail".split()
    assert [(r["case"], r["first"], r["part"]) for r in records] == [
        (*g, p) for g in groups for p in parts]
    events = defaultdict(list)
    for r in read(folder / "transfers.tsv"):
        gid = (r["case"], r["first"])
        assert gid in groups and r["part"] in parts
        events[gid + (r["part"],)].append((int(r["step"]), int(r["id"]), r["before"], r["after"]))
    columns = "domains changes counts histogram observables cif transitions complexes transfers".split()
    print("case", "first", "frames", "compared", "formed", "cross", "released",
          "moves", *"ABCDEF", sep="\t")
    pairs = dict(zip("ABCDEF", "BADCFE"))
    for k, (name, first) in enumerate(groups):
        data = {r["part"]: r for r in records[12*k:12*k+12]}
        batch = "JT"+copies if first == "residents" else copies+"JT"
        slots = "IBCODA"+batch
        frames = 0
        for part, r in data.items():
            assert slots.startswith(r["slots"])
            if part in parts[4:]:
                assert r["slots"] == slots
            start, end = int(r["start"]), int(r["end"])
            frames += end-start+1
            changes = events[name, first, part]
            assert len(changes) == int(r["changes_wall"])
            assert len({(t, i) for t, i, _, _ in changes}) == len(changes)
            assert all(start < t <= end and pairs[a] == b and r["slots"][i] in (a, b)
                       and (a not in "EF" or t <= 3) for t, i, a, b in changes)
            lines = "".join(f"{t}\t{i}\t{a}\t{b}\n" for t, i, a, b in changes)
            assert sha256(lines.encode()).hexdigest() == r["transfers"]
        for a, b in (("one", "four"), ("full", "split"), ("direct", "advanced")):
            assert all(data[a][c] == data[b][c] for c in columns)
        assert events[name, first, "tail"] == [e for e in events[name, first, "direct"] if e[0] > 6]
        kinds = list(slots)
        totals = Counter()
        for part in ("four", "split", "advanced"):
            for t, i, a, b in events[name, first, part]:
                assert kinds[i] == a
                kinds[i] = b
                totals[a] += 1
        formed = int(data["four"]["associations"])
        cross = int(data["four"]["cross"])
        released = int(data["advanced"]["releases"])
        assert formed == released == 2*(name != "cross") and cross == 2*(name == "seam")
        print(name, first, frames, 3*len(columns), formed, cross, released,
              sum(totals.values()), *(totals[c] for c in "ABCDEF"), sep="\t")


if __name__ == "__main__":
    summarize(Path(__file__).resolve().parent, "FF")
