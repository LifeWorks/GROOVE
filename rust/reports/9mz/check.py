"""Preserve both serial verdicts and count all intermediate state visits."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("length", "order", "label", "seed"))


def check(folder=ROOT):
    original = folder == ROOT
    print("rate\tlength\tstarts\tnative\tserial\timports\treturn1\treturn4\tP\tQ\tR")
    for rate in ("slow", "stop"):
        runs = rows(folder/(rate+".tsv"))
        events = rows(folder/(rate+"_events.tsv"))
        cases = list(product(("2", "3"), ("forward", "reverse"), ("distinct", "shared", "silent"),
                             ("123", "17", "832")))
        assert list(map(key, runs)) == cases
        assert [(key(r), int(r["step"])) for r in events] == list(product(cases, range(1, 11)))
        assert all(r["rate"] == rate for r in runs+events)
        final = {}
        for r in events:
            length, _, label, _ = key(r)
            step = int(r["step"])
            expected = min(step, int(length) if original else (2 if rate == "stop" else 1))
            assert int(r["state"]) == expected
            final[key(r)] = expected
            assert int(r["pip2P"]) == (expected if label == "shared" else 1)
            assert int(r["visitQ"]) == int(label == "distinct" and expected >= 2)
            assert int(r["visitR"]) == int(label == "distinct" and expected >= 3)
        for r in runs:
            assert int(r["state"]) == final[key(r)]
            assert r["native"] == r["serial"] == "4"
            assert all(r[k] == "44" for k in "parent middle active cut final".split())
            expected = "copy_numbers_time.dat"
            assert r["incoming"] == (expected if original and rate == "slow" else "ok")
            assert r["return1"] == (expected if original and r["length"] == "3" else "ok")
            assert r["return4"] == "ok"
        for length in ("2", "3"):
            group = [r for r in runs if r["length"] == length]
            passed = [sum(r[k] == "ok" for r in group) for k in ("incoming", "return1", "return4")]
            counts = [sum(int(r["state"]) == state for r in group) for state in (1, 2, 3)]
            print(rate, length, len(group), 4*len(group), 4*len(group), *passed, *counts, sep="\t")


if __name__ == "__main__":
    check()
