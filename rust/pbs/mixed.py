"""Sample explicit 3D-to-plane pairs with the serial reference only."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

source = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3Dto2D"
run, exe = (Path(x).resolve() for x in sys.argv[1:])
for name in ("normal", "oblique", "cycle", "weak", "population"):
    model = (source / "parms3dto2d.inp").read_text()
    fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10)
    if name == "cycle":
        fields.update(offRatekb=1e9)
    if name not in ("weak", "population"):
        fields.update(onRate3Dka=1e7)
    for key, value in fields.items():
        model, n = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", model)
        assert n == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    coords = None
    copies = 3850
    if name != "population":
        model = model.replace(": 850", ": 1").replace(": 3000", ": 1")
        copies = 2
        x, dz = (1.32, 1.76) if name == "oblique" else (0., 2.)
        coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {xx:8.3f}{0:8.3f}{z:8.3f}\n"
                         for i, (kind, xx, z) in enumerate([("A", x, dz - 500.), ("M", 0., -500.)], 1))
    run_trace(run / name, exe, model, copies, 10, coords, templates=source)
