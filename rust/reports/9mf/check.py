"""Check the split and plain serial continuations against the earlier recording."""
from itertools import product
from pathlib import Path
import csv

ROOT = Path(__file__).resolve().parent
COLUMNS = "shape case copies seed batch mode".split()


def load(folder, name):
    with (folder/(name+".tsv")).open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    data = {tuple(row[k] for k in COLUMNS): row for row in rows}
    assert len(data) == len(rows)
    return data


def verify(shape):
    historical = load(ROOT.parent/"9mc", shape)
    runs = load(ROOT/"review", shape)
    assert len(historical) == 96 and len(runs) == 144
    assert historical.keys() <= runs.keys()
    for key, old in historical.items():
        assert all(runs[key][k] == old[k] for k in old if k not in ("early", "late"))
    for mode in ("advance", "reuse", "current"):
        cases = []
        for (case, copies), seed, batch in product((("held", "1"), ("single", "1"), ("free", "8")),
                ("123", "17", "1", "832"), ("BCD", "BC-D", "B-CD", "B-C-D")):
            row = runs[(shape, case, copies, seed, batch, mode)]
            cases.append(row)
            count = batch.count("-")+2
            assert int(row["native"]) == int(row["imports"]) == count
            assert row["status"].split(",") == ["ok"]*count
            assert row["parent"] == row["early"] == row["late"] == "ok"
            for label in ("plain3", "plain6"):
                if mode == "advance":
                    assert row[label] == "-"
                else:
                    assert len(row[label]) == 64
            if mode == "current" and shape == "sphere":
                old = runs[(shape, case, copies, seed, batch, "reuse")]
                assert all(row[k] == old[k] for k in ("placement", "state", "plain3", "plain6"))
                assert row["file"] != old["file"]
        print(shape, mode, len(cases), sum(int(r["native"]) for r in cases),
              sum(int(r["imports"]) for r in cases), 2*len(cases),
              sum(r[k] != "-" for r in cases for k in ("plain3", "plain6")), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    print("shape\tmode\thistories\tnative\tsa1\treturns\tended")
    for boundary in ("box", "sphere"):
        verify(boundary)
