"""Summarize original and translated continuations, retaining every mismatch."""
import csv
from pathlib import Path
from itertools import permutations, product

ROOT = Path(__file__).resolve().parent
fields = ("state", "pose", "labels", "associations", "rng", "bins")


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare(direction):
    names = {f"{direction}-{''.join(order)}-{scene}-{seed}"
             for order, scene, seed in product(permutations("bcf"), ("bind", "switch", "both"), (1, 123))}
    archive = ROOT.parent/"9ud"/direction
    status = table(archive/"status.tsv")
    assert len(status) == len(names) and {r["case"] for r in status} == names
    assert all((r["exit"], r["steps"], r["reports"]) == ("0", "10", "6") for r in status)
    path = ROOT/"fixed"/direction
    reports = table(path/"reports.tsv")
    assert {r["case"] for r in reports} == names and len(reports) == len(names)
    keys = list(reports[0])[1:-1]
    assert len(keys) == 6
    files = [sum(int(r[k]) for r in reports) for k in keys]
    expected = {(name, str(t)) for name in names for t in range(1, 11)}
    history, cuts = [table(path/(k+".tsv")) for k in ("history", "cuts")]
    for rows in (history, cuts):
        assert len(rows) == len(expected) and {(r["case"], r["step"]) for r in rows} == expected
    assert all(r[k] == "1" for r in history for k in ("stock_link", "rust_link", "stock_bins", "rust_bins"))
    assert all(r[k] == "1" for r in cuts for k in ("native", "serial"))
    read = [r for r in cuts if r["read"] == "1"]
    refused = {(r["case"], r["step"], r["reason"]) for r in cuts if r["read"] != "1"}
    assert refused == {(name, "1", "nerdss-rs: overlapping free pair")
                       for name in names if name.startswith("back-") and name.endswith("-both-1")}
    assert all(r["reason"] == "-" and len(r["final_sha256"]) == 64 for r in read)
    assert all(r[k] == "1" for r in read for k in ("import_native", "import_serial"))
    assert all(r["cut_"+k] == "1" for r in read for k in fields)
    tail = sum(10-int(r["step"]) for r in read)
    for case, n, result in (
            ("fresh", len(history), [sum(int(r[k]) for r in history) for k in fields]),
            ("read", len(read), [sum(int(r["cut_"+k]) for r in read) for k in fields]),
            ("tail", tail, [sum(int(r["tail_"+k]) for r in read) for k in fields])):
        print(direction, case, n, *result, *([*files] if case == "fresh" else ["-"]*6), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("direction", "comparison", "frames", *fields, "pairs", "events", "copies",
          "trajectory", "final", "observables", sep="\t")
    for direction in ("one", "zero", "back"):
        compare(direction)
