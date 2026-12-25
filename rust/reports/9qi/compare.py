"""Evaluate the 17 prespecified paired intervals on the original seeds."""
import gzip
import math
import statistics
import struct
import sys

SEEDS = range(75001, 91385)


def measurements(fields):
    code, *bits = fields
    assert len(bits) == 5 and 0 <= code < 1 << 40
    path = [((code >> (4*t)) & 15)-1 for t in range(10)]
    assert all(a <= b <= 2 for a, b in zip([0]+path, path))
    result = {}
    reached = {k: path.index(k)+1 if k in path else 11 for k in (1, 2)}
    via = reached[1] < reached[2]
    for t in (1, 5, 10):
        result[f"left_U_{t}", .05] = int(path[t-1] != 0)
        result[f"visited_P_{t}", .05] = int(reached[1] <= t)
        result[f"direct_{t}", .05] = int(not via and reached[2] <= t)
    for t in (2, 5, 10):
        result[f"detour_{t}", .05] = int(via and reached[2] <= t)
    for name, bit, scale in zip(("pip2", "ap2", "clat", "syn", "alt"), bits, (4., 150., 78., 150., 150.)):
        value = struct.unpack("<d", struct.pack("<Q", bit))[0]
        assert math.isfinite(value) and value >= 0
        result[name+"_msd", .08] = value/scale
    return result


def evaluate(path):
    observations = {}
    with gzip.open(path, "rt") as f:
        for seed in SEEDS:
            row = list(map(int, next(f).split("\t")))
            assert len(row) == 13 and row[0] == seed
            a, b = measurements(row[1:7]), measurements(row[7:])
            for k in a:
                observations.setdefault(k, []).append((a[k], b[k]))
        assert not f.read()
    assert len(observations) == 17
    print("endpoint\tseeds\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tdecision")
    accepted = True
    for (k, margin), pairs in observations.items():
        x, y = zip(*pairs)
        diff = [b-a for a, b in pairs]
        mean = statistics.mean(diff)
        half = 3.1*statistics.stdev(diff)/math.sqrt(len(SEEDS))
        ok = abs(mean)+half < margin
        if k in ("direct_10", "detour_10", "visited_P_10"):
            ok &= any(x) and any(y)
        values = (statistics.mean(x), statistics.mean(y), mean, mean-half, mean+half, margin)
        print(k, len(pairs), *(f"{v:.10f}" for v in values), "pass" if ok else "fail", sep="\t")
        accepted &= ok
    return 0 if accepted else 1


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: compare.py metrics.tsv.gz")
    raise SystemExit(evaluate(sys.argv[1]))
