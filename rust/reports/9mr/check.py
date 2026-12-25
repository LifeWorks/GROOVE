"""Report unrounded pose differences before, during and after each turn."""
import csv
import itertools
from pathlib import Path

ROOT = Path(__file__).resolve().parent
STAGES = "start translate theta1 theta2 omega restore".split()


def verify(folder):
    with (folder/"poses.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    keys = "first seed step stage position component".split()
    expected = list(itertools.product(("syn", "alt"), ("123", "17", "832"), ("1", "2"),
                                      STAGES, ("catalyst", "tip", "plane", "head"), "xyz"))
    assert len(rows) == 864 and [tuple(row[k] for k in keys) for row in rows] == expected
    for r in rows:
        assert float(r["rust"])-float(r["cpp"]) == float(r["difference"])
    print("step\tstage\tcoordinates\tdifferent\tmax_nm")
    for step in ("1", "2"):
        for stage in STAGES:
            errors = [abs(float(r["difference"])) for r in rows if r["step"] == step and r["stage"] == stage]
            print(step, stage, len(errors), sum(e != 0 for e in errors), max(errors), sep="\t")


if __name__ == "__main__":
    verify(ROOT)
