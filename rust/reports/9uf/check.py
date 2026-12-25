"""Reconcile both original-reader continuations and keep independent decisions."""
import csv
import itertools
from pathlib import Path

root = Path(__file__).resolve().parent
fields = ("state", "pose", "labels", "associations", "rng")


def data(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def group(direction):
    cases = data(root.parent/"9ud"/direction/"status.tsv")
    cuts = data(root.parent/"9ue"/"fixed"/direction/"cuts.tsv")
    refused = {(r["case"], r["step"]) for r in cuts if r["read"] != "1"}
    rows = data(root/(direction+".tsv"))
    writers = ("cpp", "rust", "rewritten")
    expected = {(c["case"], str(t), w) for c, t, w in itertools.product(cases, range(1, 10), writers)}
    assert len(rows) == len(expected) == 972
    assert {(r["case"], r["step"], r["writer"]) for r in rows} == expected
    for row in rows:
        key = (row["case"], row["step"])
        if row["writer"] == "rewritten" and key in refused:
            assert row["exit"] == "refused" and row["frames"] == "0"
            continue
        assert row["exit"] == "0" and int(row["frames"]) == 10-int(row["step"])
        if row["writer"] in ("cpp", "rewritten"):
            assert all(row[k] == row["frames"] for k in fields)
        if row["writer"] == "rewritten":
            assert all(row["baseline_"+k] == row["frames"] for k in fields)
            assert float(row["baseline_error"]) <= 1e-10
    for w in writers:
        sample = [r for r in rows if r["writer"] == w and r["exit"] == "0"]
        metrics = list(fields) + (["baseline_"+k for k in fields] if w != "cpp" else [])
        print(direction, w, len(sample), sum(int(r["frames"]) for r in sample),
              *(sum(int(r[k]) for r in sample) for k in metrics),
              *(["-"]*5 if w == "cpp" else []), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("direction", "writer", "cuts", "frames", *fields, *("baseline_"+k for k in fields), sep="\t")
    for direction in ("one", "zero", "back"):
        group(direction)
