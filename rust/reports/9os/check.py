"""Match all rigid records to the slab control and check the dimer geometry."""
import csv
from contextlib import redirect_stdout
from io import StringIO
from math import dist, hypot
from pathlib import Path
from runpy import run_path


def rows(root, name):
    with (root/name).open() as file:
        return list(csv.DictReader(file, delimiter="\t"))


def verify(root, molecules, groups):
    with redirect_stdout(StringIO()) as summary:
        run_path(str(root.parent/"9oj/check.py"))["summarize"](root, molecules, groups)
    original = summary.getvalue().splitlines()
    assert len(original) == 4
    records = rows(root, "motion.tsv")
    owners = [(r["run"], int(r["slabs"]), int(r["step"]), int(r["rank"]))
              for r in records if r["dimer_owner"] == "1"]
    axes = rows(root, "axes.tsv")
    assert [(r["run"], int(r["slabs"]), int(r["step"]), int(r["rank"])) for r in axes] == owners
    assert len(axes) == 261
    print(original[0], "axes", "repeated", "turns", "max_abs_drift_nm", sep="\t")
    for n in (2, 3, 4):
        frozen = {}
        drift = turns = repeats = 0
        for row in axes:
            if int(row["slabs"]) != n:
                continue
            t = int(row["step"])
            vector = tuple(float(row[k]) for k in "xyz")
            if row["run"] == "rust":
                assert t == len(frozen)
                frozen[t] = vector
                if t:
                    assert dist(vector, frozen[t-1]) > 1e-10
                    turns += 1
            else:
                assert frozen[t] == vector
                repeats += 1
            error = abs(hypot(*vector)-hypot(*frozen[0]))
            assert hypot(*frozen[0]) > 0. and error < 1e-9
            drift = max(drift, error)
        assert repeats == 70 and turns == 16
        print(original[n-1], len(frozen)+repeats, repeats, turns, format(drift, ".5e"), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify(Path(__file__).resolve().parent, 63, 62)
