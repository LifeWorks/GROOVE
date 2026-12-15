"""Read-only planar models and one isolated output directory per case."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

source = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D"
run, exe = (Path(x).resolve() for x in sys.argv[1:])
for name in ("contact", "cycle", "population"):
    model = (source / "parms2D.inp").read_text()
    fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10)
    if name == "cycle":
        fields.update(offRatekb=1e9)
    for key, value in fields.items():
        model, n = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", model)
        assert n == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    coords = None
    copies = 1600
    if name != "population":
        model = model.replace(": 800", ": 1")
        copies = 2
        coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{0:8.3f}{-5:8.3f}\n"
                         for i, (kind, x) in enumerate([("A", -1), ("R", 1)], 1))
    run_trace(run / name, exe, model, copies, 10, coords, seed=1 if name == "cycle" else 123,
              templates=source, timeout=450)
