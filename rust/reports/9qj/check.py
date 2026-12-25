"""Compare the prespecified prefix with 9qi, separating paths to the final product."""
from collections import Counter
import csv
import gzip
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent


def route(path):
    assert len(path) == 10 and set(path) <= set("012") and list(path) == sorted(path)
    if path[-1] == "2":
        return "via" if "1" in path else "shortcut"
    return "U" if path[-1] == "0" else "P"


def check():
    counts = Counter()
    with (ROOT/"control.tsv").open() as table, gzip.open(ROOT.parent/"9qi/metrics.tsv.gz", "rt") as f:
        records = csv.DictReader(table, delimiter="\t")
        for seed in range(75001, 75129):
            record = next(records)
            sample = list(map(int, next(f).split()))
            assert len(sample) == 13 and int(record["seed"]) == sample[0] == seed
            serial = "".join(str(((sample[1] >> (4*t)) & 15)-1) for t in range(10))
            assert serial == record["path"] == record["original"], (seed, serial, record)
            assert all(record[k] == "ok" for k in ("native", "serial", "incoming", "return5",
                                                    "counts_row", "obs_row", "xyz_line")), seed
            assert record["same_rng"] == "10" and record["duplicate"] == "1"
            for field in ("counts", "obs", "xyz", "last", "rng"):
                assert re.fullmatch("[0-9a-f]{64}", record[field])
            counts[route(serial)] += 1
        assert next(records, None) is None
    print("route\tstarts\tsteps\tgenerator\tnative\tserial\tincoming\treturn5")
    for name in ("U", "P", "shortcut", "via"):
        n = counts[name]
        print(name, n, 10*n, 10*n, n, n, n, n, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
