"""Check all registered P11 endpoints from one identical metrics file."""
import gzip
import math
import statistics
import struct
import sys

N = 16384


def measurements(fields):
    mask, *bits = fields
    assert 0 <= mask < 1024 and len(bits) == 3
    changed = mask ^ (mask << 1)
    result = {}
    for step in (1, 5, 10):
        result[f"bound_{step}", 0.05] = (mask >> (step-1)) & 1
    result["ever", 0.05] = int(mask != 0)
    result["bound_fraction", 0.05] = bin(mask).count("1") / 10
    result["joins", 0.08] = bin(changed & mask).count("1")
    result["releases", 0.08] = bin(changed & ~mask & 1023).count("1")
    assert result["joins", 0.08] - result["releases", 0.08] == mask >> 9
    for name, value, norm in zip("ABM", bits, (300., 300., 2.)):
        msd = struct.unpack("<d", struct.pack("<Q", value))[0]
        assert math.isfinite(msd) and msd >= 0
        result[name+"_msd", 0.08] = msd / norm
    return result


def evaluate(path):
    results = {}
    with gzip.open(path, "rt") as stream:
        for seed in range(41001, 57385):
            row = list(map(int, next(stream).split("\t")))
            assert len(row) == 9 and row[0] == seed
            serial = measurements(row[1:5])
            parallel = measurements(row[5:])
            assert serial.keys() == parallel.keys()
            for k, v in serial.items():
                results.setdefault(k, []).append((v, parallel[k]))
        assert not stream.read()
    assert len(results) == 10
    print("endpoint\tseeds\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tdecision")
    accepted = True
    for (key, bound), obs in results.items():
        assert len(obs) == N
        left, right = zip(*obs)
        diff = [y-x for x, y in obs]
        delta = statistics.mean(diff)
        half = 2.81 * statistics.stdev(diff) / math.sqrt(N)
        ok = abs(delta) + half < bound
        accepted &= ok
        values = [statistics.mean(left), statistics.mean(right), delta, delta-half, delta+half, bound]
        print(key, N, *(f"{x:.10f}" for x in values), "pass" if ok else "fail", sep="\t")
    return 0 if accepted else 1


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: compare.py metrics.tsv.gz")
    raise SystemExit(evaluate(sys.argv[1]))
