"""Check unchanged regional samples and join both serial controls by seed."""
import csv
from itertools import zip_longest
from pathlib import Path
import gzip
import sys

HERE = Path(__file__).resolve().parent


def decode(bits):
    return "".join(str(((bits >> (4*t)) & 15)-1) for t in range(10))


def compare(source, target):
    with (HERE.parent/"9nk/review/control.tsv").open() as f:
        prefix = {int(r["seed"]): r["path"] for r in csv.DictReader(f, delimiter="\t")}
    assert list(prefix) == list(range(58001, 58129))
    counts = [0]*4
    n = changed = 0
    with gzip.open(HERE.parent/"9nj/metrics.tsv.gz", "rt") as a, gzip.open(source, "rt") as b, target.open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("seed default compatibility regional first".split())
        for n, rows in enumerate(zip_longest(a, b), 1):
            left, right = [list(map(int, line.split())) for line in rows]
            seed = 58000+n
            assert left[0] == right[0] == seed and len(left) == len(right) == 11
            assert left[6:] == right[6:], seed
            default, compat, regional = map(decode, (left[1], right[1], left[6]))
            if seed in prefix:
                assert compat == prefix[seed], seed
            for i in range(4):
                counts[i] += left[i+2] != right[i+2]
            first = next((i for i, (x, y) in enumerate(zip(default, compat), 1) if x != y), 0)
            if first or "3" in default+compat+regional:
                out.writerow([seed, default, compat, regional, first])
            changed += bool(first)
    assert n == 16384
    print("Comparisons", n, "regional matches", n, "prefix matches", len(prefix))
    print("Changed serial paths", changed, "different squared displacements", *counts)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    compare(*map(Path, sys.argv[1:]))
