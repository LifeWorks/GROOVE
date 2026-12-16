"""Translate the two uncounted cooperative inputs for the current serial reader."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_coat/cooperative_flat_clat.dir"
    controls = root / "rust/tests/fixtures/branches"
    for tag, source in (("ten", "10x"), ("flat", "coop_none")):
        legacy = (folder / f"parms_kd100_{source}.inp").read_text()
        assert legacy.count("onRate =") == legacy.count("offRate =") == 45
        assert legacy.count("\n    clat\n") == 1
        for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1), ("restartWrite", 10)):
            legacy, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", legacy)
            assert n == 1
        legacy = legacy.replace("start parameters", "start parameters\n    checkPoint = 1")
        for case in ("population", "near", "same", "distinct", "cycle"):
            count = 100 if case == "population" else 2
            raw = legacy
            coords = None
            if count == 2:
                sites = "distinct" if case == "distinct" else "same"
                coords = (controls / f"coop-{sites}.txt").read_text()
            if case in ("same", "distinct", "cycle"):
                raw = re.sub(r"(?m)^    onRate = [0-9.]+", "    onRate = 1e7", raw)
                off = "1e9" if case == "cycle" else "0"
                raw = raw.replace("offRate = 1.00022", f"offRate = {off}")
            modern = raw.replace("\n    clat\n", f"\n    clat : {count}\n")
            modern = modern.replace("onRate =", "onRate3Dka =").replace("offRate =", "offRatekb =")
            work = run / f"{tag}_{case}"
            run_trace(work, exe, modern, count, 10, coords, templates=folder, sites=3)
            (work / "legacy.inp").write_text(raw)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
