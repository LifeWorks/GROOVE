"""Probe soluble rotating bodies with the guarded spherical C++ executable."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

fixtures = root / "rust/tests/fixtures"
cases = {"two": ("homoTrimer", "sites/homoTrimer-contact", 2),
         "seven": ("clathrin", "branches/1-same", 7)}


def prepare(label, mode):
    template, source, sites = cases[label]
    d = root / "sample_inputs/VALIDATE_SUITE" / template
    short = (fixtures / (source + ".inp")).read_text()
    model, n = re.subn(r"    WaterBox = .*", "    isSphere = true\n    sphereR = 100", short)
    assert n == 1
    coords = None
    if mode != "free":
        coords = (fixtures / (source + ".txt")).read_text()
    if mode == "cycle":
        model, n = re.subn(r"    offRatekb = .*", "    offRatekb = 1e9", model, count=1)
        assert n == 1
    if mode == "wall":
        rows = []
        for line in coords.splitlines():
            x = float(line[30:38]) + (98.28 if sites == 2 else 89.99)
            rows.append(line[:30] + f"{x:8.3f}" + line[38:] + "\n")
        coords = "".join(rows)
    return d, model, coords, sites


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in ("free", "bound", "cycle", "wall"):
        for label in cases:
            d, model, coords, sites = prepare(label, mode)
            run_trace(run / (label + "-" + mode), exe, model, 2, 10, coords, templates=d, sites=sites)
