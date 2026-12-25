"""Compare equivalent inputs while keeping different input fingerprints observable."""
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent


def table(path):
    with (here/path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    assert (here/"compact/additions.tsv").read_bytes() == (here/"full/additions.tsv").read_bytes()
    cases = ["-".join(k) for k in product(("box", "sphere"), "UP", ("held","free"))]
    runs = table("compact/additions.tsv")
    assert len(runs) == len(cases)*16
    prefixes = {(r["case"], r["run"]): int(r["prefix"]) for r in runs}
    assert len(prefixes) == len(runs)
    a, b = (table(style+"/cuts.tsv") for style in ("compact","full"))
    assert len(a) == len(b) == 448
    for x, y in zip(a, b):
        diff = {k for k in x if x[k] != y[k]}
        assert diff <= {"writer", "history"}
        assert ("writer" in diff) == (prefixes[x["case"], x["run"]] >= 2)
    print("case", "segments", "cuts", "direct", "first_add", "late", "cross", "linked_migrations", sep="\t")
    for case in cases:
        lines = [r for r in runs if r["case"] == case]
        cuts = [r for r in a if r["case"] == case]
        assert len(lines) == 16 and len(cuts) == 56
        traces = {r["run"]:r["trace"] for r in lines}
        assert traces["direct"] == traces["hybrid"] == traces["staged"]
        assert traces["partial"] == traces["advanced"]
        assert traces["final"] == traces["final_many"]
        assert traces["final"].endswith(traces["tail"])
        if case.endswith("free"):
            assert ("D" if "-U-" in case else "E") in traces["direct"]
        cross = sum(int(r["cross"]) for r in lines)
        linked = sum(int(r["migrated_linked"]) for r in lines)
        print(case, len(lines), len(cuts), traces["direct"], traces["partial"], traces["final"], cross, linked, sep="\t")
