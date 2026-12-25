"""Recheck all first and second frames against stock and the unchanged placement."""
from itertools import product
from pathlib import Path
from math import dist
from hashlib import sha256
import csv

ROOT = Path(__file__).resolve().parent


def check():
    with (ROOT/"routes.tsv").open() as f:
        data = list(csv.DictReader(f, delimiter="\t"))
    groups = ("syn", "alt"), ("distinct", "shared")
    routes = [("via", "none", "-")]
    for k in ("first", "last"):
        routes.append(("shortcut", k, "10000000"))
        routes.extend(("via", k, r) for r in ("0", "1", "10000000"))
    expected = [(a, b, *route, str(t)) for a, b, route, t in product(*groups, routes, (1, 2))]
    assert len(data) == len(expected) == 72
    frozen = {}
    print(*"first label route order rate step state gap pose_changed RNG_changed".split(), sep="\t")
    for r, key in zip(data, expected):
        assert tuple(r[k] for k in ("first", "label", "branch", "order", "rate", "step")) == key
        first, label, route, order, rate, t = key
        assert r["cpp"] == "0" and r["distance"] == r["stock_distance"]
        assert all(r[k] == "1" for k in ("poses", "rng", "counts", "labels"))
        each = tuple(int(r[k]) for k in "UPQ")
        assert sorted(each) == [0, 0, 1]
        state = "UPQ"[each.index(1)]
        entry, end = ("P", "Q") if first == "syn" else ("Q", "P")
        assert state == (end if route == "shortcut" or (order == "none" and t == "2") else entry)
        trial = (r["coords"], r["frame"], r["generator"])
        coords, frame, rng = frozen.setdefault((first, route, t), trial)
        assert coords == r["coords"]
        changed = order != "none" and route == "via"
        assert (r["frame"] != frame) == (r["generator"] != rng) == changed
        if changed:
            assert trial == frozen.setdefault((first, "three", t), trial)
        if first == "syn" and label == "distinct" and route == "via" and rate in ("0", "-") and order != "first":
            case = ROOT/("two" if order == "none" else "three")
            assert sha256((case/"coords.txt").read_bytes()).hexdigest() == coords
            pose = (case/"trajectory.xyz.txt").read_text().splitlines()[int(t)*21:(int(t)+1)*21]
            assert sha256("\n".join(pose).encode()).hexdigest() == r["frame"]
            point, tip = [[float(x) for x in pose[i].split()[1:]] for i in (3, 20)]
            assert abs(dist(point, tip)-float(r["distance"])) < 1e-12
        print(*key, state, r["distance"], int(r["frame"] != frame), int(r["generator"] != rng), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
