"""Check recorded six-decimal crossings against both full serial checkpoints."""
from decimal import Decimal
from pathlib import Path
import sys


# Absolute update, zero-based XYZ body/site row, one-based coordinate.
ALLOWED = {
    "carry-fresh": {(8, row, 2) for row in (0, 1, 3)},
    "carry-5-generated": {(7, 7, 1)},
    "cross_bound-1-generated": {(6, 6, 1)},
    "carry4-fresh": {(7, 11, 1)},
    "probe0_1-1-generated": {(8, 12, 1)},
    "probe0_4-1-generated": {(10, 10, 2)},
    "probe1_1-fresh": {(6, 13, 3)},
    "probe1_1-5-generated": {(6, 13, 3)},
    "probe1_2-2-generated": {(7, 8, 1)},
    "probe1_2-5-generated": {(10, 11, 2)},
    "probe1_4-1-generated": {(6, 7, 3)},
    "probe1_4-2-generated": {(7, 12, 1)},
    "probe2_2-2-generated": {(7, 10, 3)},
}
for name in ("chain", "closure"):
    ALLOWED[name + "-fresh"] = {(10, 28, 2)}
    ALLOWED[name + "-1-generated"] = {(6, 10, 2)}
    ALLOWED[name + "-2-generated"] = {(6, 10, 2)}
    ALLOWED[name + "-3-generated"] = {(9, 22, 2)}
for copies in (1, 2, 4):
    ALLOWED[f"probe2_{copies}-fresh"] = {(1, 13, 3)}


def positions(root, step):
    data = (root / "RESTARTS" / f"restart{step}.dat").read_bytes()
    lines = iter(data.split(b"#All Molecules and coordinates", 1)[1].splitlines()[1:])
    count = int(next(lines).split()[0])
    result = []
    for index in range(count):
        if int(next(lines).split()[0]) != index:
            raise ValueError("unexpected slot order")
        next(lines)
        coords = [next(lines).split()]
        for _ in range(3):
            next(lines)
        for _ in range(int(next(lines))):
            bound = int(next(lines).split()[-1])
            coords.append(next(lines).split())
            if bound:
                next(lines)
        for _ in range(6):
            next(lines)
        if index:  # The implicit carrier has no XYZ rows.
            result.extend(coords)
    return result


def compare(ref, got, file, sample):
    a, b = [(root / file).read_bytes().splitlines(keepends=True) for root in (ref, got)]
    size = int(a[0]) + 2
    if file == "trajectory.xyz":
        if len(a) != 12 * size or a[-size:] != a[-2*size:-size]:
            raise ValueError("missing repeated stock terminal frame")
        a = a[:-size]
    if len(a) != len(b) or len(a) % size:
        raise ValueError("frame count changed")
    for i, (left, right) in enumerate(zip(a, b)):
        if left == right:
            continue
        row = i % size - 2
        if row < 0:
            raise ValueError("XYZ header changed")
        step = int(a[i-row-1].split()[1]) if file.endswith("trajectory.xyz") else 10
        x, y = left.split(), right.split()
        if len(x) != 4 or len(y) != 4 or x[0] != y[0] or x == y:
            raise ValueError((sample, file, i, left, right))
        raw = [positions(root, step) for root in (ref, got)]
        if any(len(points) != size - 2 for points in raw):
            raise ValueError("checkpoint and XYZ sizes differ")
        for col in range(1, 4):
            if x[col] == y[col]:
                continue
            p, q = (Decimal(points[row][col-1].decode()) for points in raw)
            if ((step, row, col) not in ALLOWED.get(sample, ())
                    or abs(p-q) > Decimal("1e-8")
                    or [f"{v:.6f}".encode() for v in (p, q)] != [x[col], y[col]]):
                raise ValueError((sample, file, i+1, col, p, q))
            print(sample, file, i+1, col, p, q, sep="\t")


if __name__ == "__main__":
    compare(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:])
