"""Replay the two crowded cuts and check the complete unaffected prefixes."""
from itertools import product
from math import dist
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "9po"


def crowded(name, path):
    frame = (path / "restart.rsdat").read_text().splitlines()
    assert frame[0].split()[:2] == ["NERDSS-RS", "30"]
    assert frame[1].split()[1:3] == ["3", "8"]
    body = [p.split() for p in frame[3:11]]
    assert [int(p[0]) for p in body] == list(range(8))
    points = [list(map(float, p[2:5])) for p in body]
    pairs = [(dist(points[a], points[b]), a, b) for a, b in product(range(4), range(4, 8))]
    label = int((path / "observables_time.dat.txt").read_text().splitlines()[-1].split(",")[1])
    high = sum(int(p[-1]) for p in body[:4])
    assert high-2 == label
    print(name, high, label, repr(dist(points[1], points[5])), *min(pairs), sep="\t")
    return frame, pairs


def main():
    for mode, key in product(("contact", "release", "birth"), ("runs", "states", "saved")):
        name = f"{mode}_{key}.tsv"
        old = (OLD / name).read_bytes()
        new = (HERE / name).read_bytes()
        if mode == "contact":
            assert new.startswith(old) and new != old
            assert old.count(b"\n") - 1 == dict(runs=330, states=424, saved=202)[key]
        else:
            assert old == new
    print(*"version high net distance_1_5 closest left right".split(), sep="\t")
    old, before = crowded("9po", OLD / "failure")
    new, after = crowded("9pr", HERE / "fixed")
    # Same generator, first change and recorded encounters. Rejecting
    # the second conversion also changes which free sites can diffuse.
    assert old[1:4] == new[1:4] and old[8] == new[8] and old[11:-1] == new[11:-1]
    assert [i for i in range(8) if old[i+3].split()[-1] != new[i+3].split()[-1]] == [1]
    assert (old[-1], new[-1]) == ("1", "0")
    assert [(a, b) for d, a, b in before if d < 1-1e-10] == [(1, 5)]
    assert all(d >= 1-1e-10 for d, _, _ in after)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
