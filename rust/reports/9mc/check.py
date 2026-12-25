"""Verify each grouping, prefix and diagnostic return against the registered grid."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def verify(shape):
    with (ROOT/(shape+".tsv")).open() as f:
        data = list(csv.DictReader(f, delimiter="\t"))
    histories = {tuple(r[k] for k in "case copies seed mode batch".split()): r for r in data}
    assert len(histories) == len(data) == 96
    groups = ("BCD", "BC-D", "B-CD", "B-C-D")
    for mode in ("advance", "reuse"):
        chosen = []
        for (case, copies), seed in product((("held", "1"), ("single", "1"), ("free", "8")),
                                             ("123", "17", "1", "832")):
            batch = [histories[case, copies, seed, mode, g] for g in groups]
            for r in batch:
                assert r["shape"] == shape
                tests = r["batch"].count("-")+2
                assert int(r["native"]) == int(r["imports"]) == tests
                assert r["status"].split(",") == ["ok"]*tests and r["parent"] == "ok"
                assert 0 <= int(r["initial"]) <= int(copies)
                assert 0 <= int(r["bound"]) <= 4*int(copies)
                if mode == "advance":
                    assert r["early"] == r["late"] == "ok"
                else:
                    changed = (shape, case, seed, r["batch"]) == ("sphere", "free", "123", "BCD")
                    assert r["early"] == ("counts-4" if changed else "rng-4")
                    assert r["late"] == "rng-7"
            assert len({r["file"] for r in batch}) == 4
            if mode == "advance":
                for k in ("initial", "bound", "placement", "state"):
                    assert len({r[k] for r in batch}) == 1
            chosen.extend(batch)
        print(shape, mode, len(chosen), *(sum(int(r[k]) for r in chosen)
              for k in ("native", "imports")), *(sum(r[k] == "ok" for r in chosen)
              for k in ("parent", "early", "late")), *(len({r[k] for r in chosen})
              for k in ("placement", "state")), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    print("shape\tmode\thistories\tnative\tsa1\tparent\treturn3\treturn6\tplacements\tstates")
    for boundary in ("box", "sphere"):
        verify(boundary)
