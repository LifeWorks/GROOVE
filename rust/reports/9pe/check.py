"""Reconcile declared origins, state sequences, observations and both returns."""
import csv
from itertools import product
from pathlib import Path
import re

BASE = Path(__file__).resolve().parent
ORDERS = ("UQP", "QUP", "PQU", "UUQ", "QQU")
KEYS = list(product(ORDERS, ("distinct", "shared", "silent"), ("1", "17", "123"), ("first", "both")))
OUTPUTS = "counts observables xyz last rng centers".split()


def read(name):
    with (BASE/(name+".tsv")).open() as file:
        return list(csv.DictReader(file, delimiter="\t"))


def check(edit):
    starts = read(edit)
    history = read(edit+"_steps")
    assert len(starts) == len(KEYS) and len(history) == 10*len(KEYS)
    first = second = control = native = serial = 0
    outputs = {}
    for i, (start, key) in enumerate(zip(starts, KEYS)):
        order, label, seed, align = key
        assert [start[k] for k in ("order", "label", "seed", "alignment", "edit")] == [*key, edit]
        assert all(start[k] == "ok" for k in "initial copies obs generator incoming back1 back4".split())
        assert start["native"] == start["serial"] == "4"
        native += int(start["native"])
        serial += int(start["serial"])
        values = tuple(start[k] for k in OUTPUTS)
        assert all(re.fullmatch("[0-9a-f]{64}", v) for v in values)
        outputs[key] = values
        target = "P"+order[1:] if align == "first" else order.replace("U", "P", 1).replace("Q", "P", 1)
        assert all(start[k] == target for k in ("one", "four", "final"))
        counts = [target.count(x) for x in "UPQ"]
        a = order.count("U")-counts[0]
        b = order.count("Q")-counts[2]
        assert [int(start[k]) for k in ("first", "second")] == [a, b]
        first += a
        second += b
        control += int(a+b == 0)
        for step, row in enumerate(history[10*i:10*i+10], 1):
            assert [row[k] for k in ("order", "label", "seed", "alignment", "edit")] == [*key, edit]
            assert [int(row[k]) for k in "step U P Q first second pip2P otherP".split()] == [
                step, *counts, a, b, a+b*(label == "shared"), b*(label == "distinct")]
    print(edit, len(starts), len(history), first, second, control, native, serial,
          len(starts), 2*len(starts), sep="\t")
    return outputs


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("edit\tstarts\tsteps\tU_to_P\tQ_to_P\tunchanged\tnative\tserial\tincoming\treturns")
    # No time passes between the two edits.
    assert check("stop") == check("slow")
