"""Evaluate the 14 prespecified paired intervals on the original seeds."""
import gzip
import math
import statistics
import struct
import sys

SEEDS = range(58001, 74385)


def measurements(fields):
    code, *bits = fields
    assert len(bits) == 4 and 0 <= code < 1 << 40
    path = [((code >> (4*t)) & 15)-1 for t in range(10)]
    assert all(a <= b <= min(3, a+1) for a, b in zip([0]+path, path))
    result = {}
    for level, label in enumerate("PQR", 1):
        for step in (level, 5, 10):
            result[f"reached_{label}_{step}", .05] = int(path[step-1] >= level)
    result["progress", .05] = sum(path)/30
    for name, bit, scale in zip(("pip2", "ap2", "clat", "syn"), bits, (4., 150., 78., 150.)):
        value = struct.unpack("<d", struct.pack("<Q", bit))[0]
        assert math.isfinite(value) and value >= 0
        result[name+"_msd", .08] = value/scale
    return result


def evaluate(path):
    observations = {}
    with gzip.open(path, "rt") as f:
        for seed in SEEDS:
            row = list(map(int, next(f).split("\t")))
            assert len(row) == 11 and row[0] == seed
            a, b = measurements(row[1:6]), measurements(row[6:])
            for k in a:
                observations.setdefault(k, []).append((a[k], b[k]))
        assert not f.read()
    assert len(observations) == 14
    print("endpoint\tseeds\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tdecision")
    accepted = True
    for (k, margin), pairs in observations.items():
        x, y = zip(*pairs)
        diff = [b-a for a, b in pairs]
        mean = statistics.mean(diff)
        half = 3*statistics.stdev(diff)/math.sqrt(len(SEEDS))
        ok = abs(mean)+half < margin
        if k == "reached_R_10":
            ok &= any(x) and any(y)
        values = (statistics.mean(x), statistics.mean(y), mean, mean-half, mean+half, margin)
        print(k, len(pairs), *(f"{v:.10f}" for v in values), "pass" if ok else "fail", sep="\t")
        accepted &= ok
    return 0 if accepted else 1


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: compare.py metrics.tsv.gz")
    raise SystemExit(evaluate(sys.argv[1]))
