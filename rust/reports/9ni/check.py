"""Verify each of the serial returns and label histories after four edits."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def rows(name):
    with (ROOT/name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def case(row):
    return row["order"], row["label"], row["seed"]


def main():
    cases = list(product(("forward", "reverse"), ("distinct", "shared", "silent"), ("123", "17", "832")))
    results, steps = rows("reopen.tsv"), rows("reopen_events.tsv")
    assert [case(r) for r in results] == cases
    assert [(case(r), int(r["step"])) for r in steps] == list(product(cases, range(1, 11)))
    checks = [mode+stage for mode in "ns" for stage in "parent one two pair paused open cut".split()]
    checks += ["final", "incoming", "continued", "return2", "return4"]
    for row in results:
        assert row["versions"].split(",") == ["44"]*8
        assert all(row[k] == "ok" for k in checks)
        assert all(len(row[k]) == 64 for k in ("counts", "obs", "xyz", "last", "rng"))
        for r in steps:
            if case(r) != case(row):
                continue
            t, state, p, q, last = (int(r[k]) for k in "step state pip2P visitQ visitR".split())
            assert state == min(t, 3)
            assert p == (state if row["label"] == "shared" else 1)
            assert q == (row["label"] == "distinct" and t >= 2)
            assert last == (row["label"] == "distinct" and t >= 3)
        assert row["state"] == "3"
    print("order\tstarts\tnative\tserial\tincoming\treturns\tframes\tthird")
    for order in ("forward", "reverse"):
        n = sum(r["order"] == order for r in results)
        print(order, n, n*7, n*7, n, n*2, n*10, n, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
