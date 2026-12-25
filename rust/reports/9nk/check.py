"""Cross-check exact serial histories with the paired P11 observations."""
import csv
import gzip
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def path(code):
    return "".join(str(((code >> 4*t) & 15)-1) for t in range(10))


def sample():
    with gzip.open(ROOT.parent/"9nj/metrics.tsv.gz", "rt") as f:
        for seed in range(58001, 74385):
            row = list(map(int, next(f).split()))
            assert len(row) == 11 and row[0] == seed
            yield seed, path(row[1]), path(row[6])
        assert not f.read()


def check(file, cases):
    with file.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert [int(r["seed"]) for r in rows] == [v[0] for v in cases]
    result = {}
    for row, (_, serial, parallel) in zip(rows, cases):
        assert len(serial) == len(parallel) == len(row["path"]) == 10
        assert all(len(row[k]) == 64 for k in ("counts", "obs", "xyz", "last", "rng"))
        checks = [int(row[k] == "ok") for k in
                  ("native", "serial", "incoming", "return5", "counts_row", "obs_row", "xyz_line")]
        checks += [int(row["same_rng"]), int(row["duplicate"]), int(row["original"] == row["path"]), int(row["path"] == serial)]
        key = ("UPQR"[int(serial[-1])], "UPQR"[int(row["path"][-1])])
        group = result.setdefault(key, [0]*(1+len(checks)))
        result[key] = [x+y for x, y in zip(group, [1]+checks)]
    print("default_end\tcompatibility_end\tstarts\tnative\tserial\tincoming\treturn5\tcounts\tobs\txyz\trng\tduplicate\tcpp_path\tdefault_path")
    for key in sorted(result):
        print(*key, *result[key], sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    from itertools import islice
    check(ROOT/"review/control.tsv", list(islice(sample(), 128)))
