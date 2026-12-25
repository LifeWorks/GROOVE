"""Check all registered P11 endpoints from one identical metrics file."""
import gzip
import math
import statistics
import struct
import sys

N = 8192
names = "IBCODA"


def measurements(fields):
    flags, bits = fields[:6], fields[6:]
    assert len(fields) == 12 and flags[0] == flags[3] == 0
    result = {}
    for i in (1, 2, 4, 5):
        changed = flags[i]
        assert 0 <= changed < 1024
        other = bin(changed).count("1")
        crossings = bin((changed ^ (changed << 1)) & 1023).count("1")
        for key, value, bound in (("first", changed & 1, 0.05), ("last", changed >> 9, 0.05),
                                  ("away", other / 10, 0.05), ("passages", crossings, 0.15)):
            result[names[i]+"_"+key, bound] = value
    for i, d in enumerate((4, 13, 7, 4, 7, 13)):
        msd = struct.unpack("<d", struct.pack("<Q", bits[i]))[0]
        assert math.isfinite(msd) and msd >= 0
        result[names[i]+"_msd", 0.08] = msd/(6*d)
    return result


def evaluate(path):
    results = {}
    with gzip.open(path, "rt") as stream:
        for seed in range(31001, 39193):
            row = list(map(int, next(stream).split("\t")))
            assert len(row) == 25 and row[0] == seed
            serial = measurements(row[1:13])
            parallel = measurements(row[13:])
            assert serial.keys() == parallel.keys()
            for k, v in serial.items():
                results.setdefault(k, []).append((v, parallel[k]))
        assert not stream.read()
    assert len(results) == 22
    print("endpoint\tseeds\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tdecision")
    accepted = True
    for (key, bound), obs in results.items():
        assert len(obs) == N
        left, right = zip(*obs)
        diff = [y-x for x, y in obs]
        delta = statistics.mean(diff)
        half = 3.10 * statistics.stdev(diff) / math.sqrt(N)
        ok = abs(delta) + half < bound
        accepted &= ok
        values = [statistics.mean(left), statistics.mean(right), delta, delta-half, delta+half, bound]
        print(key, N, *(f"{x:.10f}" for x in values), "pass" if ok else "fail", sep="\t")
    return 0 if accepted else 1


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: compare.py metrics.tsv.gz")
    raise SystemExit(evaluate(sys.argv[1]))
