"""Compare unweighted planar probabilities in paired serial restart dumps."""
from pathlib import Path
import math
import sys


def records(path):
    lines = iter(path.read_text().split("#All Molecules and coordinates", 1)[1].splitlines()[1:])
    count, active = map(int, next(lines).split())
    assert count == active
    out = {}
    for i in range(count):
        assert int(next(lines).split()[0]) == i
        for _ in range(6):
            next(lines)
        linked = int(next(lines).split()[-1])
        next(lines)  # site coordinates
        if linked:
            next(lines)  # bond
        arrays = []
        for _ in range(6):
            length, *items = next(lines).split()
            assert int(length) == len(items)
            arrays.append(items)
        assert len({len(items) for items in arrays}) == 1
        for j, _, _, weight, survival, distance in zip(*arrays):
            pair = tuple(sorted((i, int(j))))
            assert pair not in out
            d, w, s = map(float, (distance, weight, survival))
            assert all(map(math.isfinite, (d, w, s))) and w > 0
            out[pair] = d, w, s
    return out


def compare(root):
    total = compared = outside = 0
    peak = (0., None)
    for step in range(1, 11):
        name = f"RESTARTS/restart{step}.dat"
        cpp = records(root / "source/plane" / name)
        rust = records(root / "plane/full" / name)
        total += len(cpp)
        for pair, (distance, weight, survival) in cpp.items():
            outside += int(not 0 <= survival <= 1)
            # C++ retains some entries consumed by an association.
            if pair not in rust:
                continue
            d, w, s = rust[pair]
            assert abs(d - distance) < 1e-8, (step, pair)
            compared += 1
            delta = abs((1 - survival) / weight - (1 - s) / w)
            if delta > peak[0]:
                peak = delta, (step, pair)
    print("planar encounter records", total, "compared", compared,
          "outside [0,1]", outside, "maximum unweighted error", peak)
    assert compared and peak[0] <= 1e-4


if __name__ == "__main__":
    compare(Path(sys.argv[1]))
