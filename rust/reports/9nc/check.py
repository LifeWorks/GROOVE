"""Account for every native, export, import and stock trajectory verdict."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent
FIELDS = "length order label seed".split()


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return tuple(r[k] for k in FIELDS)


def header():
    print("stage\trate\tlength\tstarts\tnative\tserial\tincoming\treturn1\tstock_xyz\tmt\tstock_state\tstate")


def check(folder, stage):
    rates = ("10",) if stage == "9ng" else ("10", "10000")
    for rate in rates:
        data = rows(folder/("diagnostic.tsv" if stage == "9ng" else rate+".tsv"))
        if stage == "9nd" and rate == "10000":
            assert not data
            assert "incompatible encounter history" in (folder/"10000.full.log.txt").read_text()
            continue
        assert list(map(key, data)) == list(product(("2", "3"), ("forward", "reverse"),
                                                   ("distinct", "shared"), ("123", "17", "832")))
        for row in data:
            length, _, _, _ = key(row)
            old = stage == "9nc"
            expected = 1 if rate == "10000" else (int(length) if stage == "9ng" else 2)
            actual = 1 if old or rate == "10000" else int(length)
            assert row["rate"] == rate and row["native"] == "ok"
            assert row["serial"] == row["incoming"] == ("exit-1" if old else "ok")
            assert (int(row["cpp_state"]), int(row["state"])) == (expected, actual)
            equal = actual == expected
            assert row["return1"] == ("ok" if equal else "copy_numbers_time.dat")
            assert all(int(row[k]) == equal for k in ("cpp_counts", "cpp_obs", "cpp_xyz"))
            assert int(row["cpp_rng"]) == (10 if equal else min(actual, expected))
            assert all(len(row[k]) == 64 for k in "counts obs xyz last rng".split())
        for length in ("2", "3"):
            group = [r for r in data if r["length"] == length]
            passed = [sum(r[k] == "ok" for r in group) for k in ("native", "serial", "incoming", "return1")]
            totals = [sum(int(r[k]) for r in group) for k in ("cpp_xyz", "cpp_rng")]
            print(stage, rate, length, len(group), *passed, *totals, group[0]["cpp_state"], group[0]["state"], sep="\t")


if __name__ == "__main__":
    header()
    check(ROOT, "9nc")
