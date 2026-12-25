"""Verify every nonterminal contact return to an original or corrected C++ program."""
import csv
from itertools import groupby, product
from math import isfinite
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def verify():
    expected = read(ROOT.parent/"9qw/archive.tsv")
    rows = read(ROOT/"return.tsv")
    fields = ("case","variant","program")
    outputs = ("state","pose","label","rng")
    stream = iter(rows)
    assert len(expected) == 1600 and len(rows) == 2880
    for source in expected[::10]:
        for writer,t in product(("cpp","rust"),range(1,10)):
            row = next(stream)
            assert all(row[k] == source[k] for k in fields)
            assert (row["writer"],int(row["step"]),int(row["frames"]),int(row["status"])) == (
                writer,t,10-t,0)
            error = float(row["max_error"])
            assert isfinite(error) and error >= 0.
            for k in outputs:
                n = int(row[k])
                first = row["first_"+k]
                assert 0 <= n <= 10-t
                if n == 10-t:
                    assert first == "-"
                else:
                    assert t < int(first) <= t+n+1
                if writer == "cpp" or (row["variant"] == "adjusted" and k != "pose"):
                    assert n == 10-t
            assert (error == 0.) == (row["first_pose"] == "-")
            if row["variant"] == "adjusted":
                assert error <= 1e-10

    def key(r):
        return r["program"],r["writer"]

    print("program","writer","returns","frames",*outputs,"max_error",sep="\t")
    for pair,items in groupby(sorted(rows,key=key),key=key):
        group = list(items)
        print(*pair,len(group),*(sum(int(r[k]) for r in group) for k in ("frames",*outputs)),
              max(float(r["max_error"]) for r in group),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
