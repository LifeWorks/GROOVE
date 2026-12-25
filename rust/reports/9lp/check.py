"""Keep the failed C++ imports distinct from the corrected verdicts."""
import csv
import itertools
from pathlib import Path

root = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    print("edit\tcases\tv49\tnative\tserial\tinitial\tterminal\told_import_fail\timport_ok\treturn_ok")
    for mode in ("slow", "stop"):
        before = read(root.parent / "9lo" / (mode + ".tsv"))
        rows = read(root / "review" / (mode + ".tsv"))
        keys = [(r["first"], r["labels"], r["case"], r["seed"]) for r in rows]
        assert keys == list(itertools.product(("syn", "alt"), ("distinct", "shared", "silent"),
                                                ("switch", "ordinary", "survive", "side", "plane"),
                                                ("123", "17")))
        assert len(before) == len(rows) == 60
        for old, row in zip(before, rows):
            assert old["incoming"] == "import" and row["incoming"] == "ok"
            assert row == dict(old, incoming="ok")
            assert row["edit"] == mode
            assert row["return1"] == row["return4"] == "ok"
            assert row["parent"] == row["cut"] == row["final"] == "19"
            assert row["middle"] == row["active"] and row["middle"] in ("19", "49")
            assert row["native"] == row["serial"] == "4"
            assert 0 <= int(row["initial"]) <= int(row["terminal"]) <= 1
        print(mode, len(rows), sum(r["middle"] == "49" for r in rows),
              *(sum(int(r[k]) for r in rows) for k in ("native","serial","initial","terminal")),
              len(before), len(rows), 2*len(rows), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    check()
