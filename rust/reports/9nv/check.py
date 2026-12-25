"""Reconcile live adapter labels, full digests and rate cuts."""
from pathlib import Path
from collections import defaultdict
import csv

root = Path(__file__).resolve().parent


def read(filename):
    with filename.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def summarize(path, cases, moving=False):
    steps, records = defaultdict(list), defaultdict(dict)
    for row in read(path/"anchor_events.tsv"):
        steps[row["case"], row["order"], row["part"]].append(row)
    for row in read(path/"domain_anchors.tsv"):
        name, order, part = (row[k] for k in ("case", "order", "part"))
        entries = records[name, order]
        assert part not in entries
        entries[part] = row
    assert set(records) == {(name, order) for order in ("UP", "PU") for name in cases}
    fields = "domains changes counts histogram observables transitions complexes cif".split()
    print("case order segments frames cross linked released gap".replace(" ", "\t"))
    for (name, order), group in sorted(records.items()):
        expected = dict(four="one", held_many="held", advanced="full")
        if moving:
            expected.update(travel="straight", release="full")
        for part, original in expected.items():
            for field in fields:
                assert group[part][field] == group[original][field], (name, order, part, field)
        assert len(group) == (13 if moving else 10)
        active = name != "far"
        n = 0
        gap = None
        for part, row in group.items():
            begin, end = int(row["start"]), int(row["end"])
            track = steps.pop((name, order, part))
            assert [int(x["step"]) for x in track] == list(range(begin, end+1))
            for x in track:
                n += 1
                step = int(x["step"])
                assert int(x["converted"]) == int(step > 0)
                assert int(x["bound"]) == int(active and step in (2, 3))
                if step == 0:
                    assert min(float(x[k]) for k in ("head", "side")) >= 1.001
                if step == 1:
                    if gap is None:
                        gap = x["head"]
                    assert gap == x["head"]
            assert int(row["associations"]) == int(active and begin < 2 <= end)
            assert int(row["releases"]) == int(active and begin < 4 <= end)
        front = group["travel" if moving else "four"]
        assert int(front["cross"]) == int(name in ("boundary", "moving"))
        assert int(front["migrated_linked"]) == int(moving)
        print(name, order, len(group), n, front["cross"], front["migrated_linked"],
              group["advanced"]["releases"], gap, sep="\t")
    assert not steps


if __name__ == "__main__":
    for tail in ("", "_events"):
        assert (root/"check"/f"previous{tail}.tsv").read_bytes() == (
            root.parent/"9nh"/f"stop{tail}.tsv").read_bytes()
    summarize(root/"check", ("near", "far", "boundary"))
