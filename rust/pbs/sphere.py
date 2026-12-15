"""Capture serial probes for the sphere and implicit surface."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

run, exe = (Path(x).resolve() for x in sys.argv[1:])
root = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE/sphere"
for name in ("free", "population", "near", "contact", "cycle"):
    model = (root / "parms_sphere.inp").read_text()
    fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10)
    if name in ("contact", "cycle"):
        fields.update(offRatekb=1e9 if name == "cycle" else 0.)
        model = model.replace("IL : 600", "IL : 15000")
    for key, value in fields.items():
        model, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", model)
        assert n == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    copies = 500 if name == "population" else 1
    model = model.replace("A  : 500", f"A  : {copies}")
    coords = None
    if name not in ("free", "population"):
        coords = f"ATOM  {1:5} COM    A  {1:4}    {70:8.3f}{70:8.3f}{0:8.3f}\n"
    model = "\n".join(line.rstrip() for line in model.splitlines()).strip()+"\n"
    run_trace(run / name, exe, model, copies, 10, coords, templates=root, sites=1)
