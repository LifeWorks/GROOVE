"""Check every removed entry, including its distance, weight and source."""
import csv
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "9pr"


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare(mode, root=HERE):
    removed = defaultdict(set)
    for row in rows(OLD / "bound.tsv"):
        if row["mode"] == mode:
            key = tuple(row[c] for c in ("case", "seed", "cut", "step"))
            item = "{}-{}:{}:{}:{}:{}".format(*(row[c] for c in "owner peer distance weight state channel".split()))
            assert item not in removed[key]
            removed[key].add(item)

    def new(name):
        return root / (mode+"_"+name if root == HERE else name)

    for name in ("states.tsv", "runs.tsv"):
        assert (OLD / (mode+"_"+name)).read_bytes() == new(name).read_bytes()
    before = rows(OLD / (mode+"_saved.tsv"))
    after = rows(new("saved.tsv"))
    assert len(before) == len(after)
    touched = total = count = 0
    for left, right in zip(before, after):
        key = tuple(left[c] for c in ("case", "seed", "cut", "step"))
        prior = [] if left["records"] == "-" else left["records"].split(",")
        bad = removed.pop(key, set())
        assert bad <= set(prior)
        good = [item for item in prior if item not in bad]
        touched += int(bool(bad))
        total += len(bad)
        count += len(prior)
        assert len(prior) == int(left["histories"])
        left.update(records=",".join(good) or "-", histories=str(len(good)))
        assert left == right, (mode, key)
    assert not removed
    assert total == {"contact": 0, "release": 34, "birth": 184}[mode]
    print(mode, len(after), touched, count, total, count-total, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print(*"mode checkpoints changed old removed kept".split(), sep="\t")
    for kind in ("contact", "release", "birth"):
        compare(kind)
