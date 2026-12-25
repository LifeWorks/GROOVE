"""Recheck all pose stages, original imports and intermediate RNG records."""
import csv
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent


def check():
    runpy.run_path(str(BASE/"9mr/check.py"))["verify"](ROOT)
    with (ROOT/"poses.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for r in rows:
        if r["step"] == "1" and r["stage"] == "restore":
            assert float(r["difference"]) == 0
        if r["stage"] == "restore":
            assert abs(float(r["difference"])) < 8.105e-13
    mp = runpy.run_path(str(BASE/"9mp/check.py"))
    mp["header"]()
    for rate in ("slow", "stop"):
        mp["verify"](ROOT/"audit", rate)


if __name__ == "__main__":
    check()
