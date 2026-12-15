"""Short two-site spherical propagation probes using the serial model."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

root = Path(__file__).resolve().parents[2] / "sample_inputs/testAdd/sphere"
cases = {"small": (root / "1", 70), "large": (root, 341)}
modes = ("free", "near", "population", "capture", "cycle")


def prepare(label, mode):
    directory, radius = cases[label]
    model = (directory / "parms.inp").read_text()
    for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10).items():
        model, n = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", model)
        assert n == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    copies = 100 if mode == "population" else 1
    model = model.replace("A : 100", f"A : {copies}")
    coords = None
    if mode in ("capture", "cycle"):
        sites = 3300 if label == "small" else 79000
        model = re.sub(r"(?m)^ *M *:.*$", f"    M : {sites}", model)
        model = re.sub(r"(?m)^ *onRate3DMacro *=.*$", "    onRate3Dka = 1e7", model)
        off = 1e15 if mode == "cycle" else 0
        model = re.sub(r"(?m)^ *offRateMacro *=.*$", f"    offRatekb = {off}", model)
    if mode not in ("free", "population"):
        x, y, z = (0.6*(radius-1.1), 0.8*(radius-1.1), 0.3)
        coords = f"ATOM  {1:5} COM    A  {1:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
    model = "\n".join(row.rstrip() for row in model.splitlines()).strip()+"\n"
    return model, copies, coords, directory


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in modes:
        for label in cases:
            model, copies, coords, directory = prepare(label, mode)
            run_trace(run / (label+"-"+mode), exe, model, copies, 10, coords, sites=2, templates=directory)
