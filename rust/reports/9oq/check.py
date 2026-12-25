"""Match each declaration to its named-state control and 9om output."""
import csv
from itertools import permutations, product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
old = run_path(str(BASE.parent/"9om/check.py"))
DECLARATIONS = ["".join(p) for p in permutations("UPQ")]
KEYS = list(product(("UPQ", "PQU", "QUP"), ("distinct", "shared", "silent"), ("1", "17", "123")))


def read(name):
    with (BASE/(name+".tsv")).open() as file:
        return list(csv.DictReader(file, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("order", "label", "seed"))


def check(edit):
    inputs = read(edit)
    steps = read(edit+"_steps")
    expected = list(product(KEYS, DECLARATIONS))
    assert [(key(row), row["declaration"]) for row in inputs] == expected
    assert len(steps) == len(inputs)*10
    references = {key(r): r for r in old["read"](edit)}
    history = {(key(r), int(r["step"])): r for r in old["read"](edit+"_steps")}
    outputs = {}
    for i, (case, row) in enumerate(zip(expected, inputs)):
        placement, declaration = case
        ref = references[placement]
        counts = row["counts"]
        assert len(counts) == 64
        assert (counts == ref["counts"]) == (declaration == "UPQ")
        assert {k: row[k] for k in ref if k != "counts"} == {k: v for k, v in ref.items() if k != "counts"}
        assert all(row[k] == "ok" for k in "initial copies obs generator incoming back1 back4".split())
        assert row["native"] == row["serial"] == "4"
        for t, r in enumerate(steps[10*i:10*i+10], 1):
            assert r.pop("declaration") == declaration
            assert r == history[placement, t]
        outputs[case] = tuple(row[k] for k in old["OUTPUTS"])
    for placement in KEYS:
        assert len({outputs[placement, d][0] for d in DECLARATIONS}) == 6
    n = len(inputs)
    print(edit, len(KEYS), len(DECLARATIONS), n, len(steps), n*4, n*4, n, n*2, sep="\t")
    return outputs


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("edit\tstarts\tdeclarations\tinputs\tsteps\tnative\tserial\tincoming\treturns")
    assert check("stop") == check("slow")
