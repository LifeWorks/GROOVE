"""Two-site association reference traces from the production serial solver."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

run, exe = (Path(x).resolve() for x in sys.argv[1:])
root = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE"
for folder, kind, radius in [("homoTrimer", "A", 0.729108), ("hexamer", "hex", 1.)]:
    source = root / folder
    original = next(source.glob("*.inp")).read_text()
    for name in ("free", "contact", "cycle", "population"):
        model = original
        fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10, transitionWrite=10)
        if name in ("contact", "cycle"):
            fields.update(onRate3Dka=1e7, offRatekb=1e9 if name == "cycle" else 0)
        for key, value in fields.items():
            model, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", model)
            assert n == 1
        model = re.sub(r"(?im)^\s*checkPoint\s*=.*$", "", model)
        model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
        copies = 1000
        if name != "population":
            copies = 2
            model, n = re.subn(rf"(?im)^\s*{kind}\s*:\s*1000.*$", f"\n    {kind} : 2", model)
            assert n == 1
        coords = None
        if name in ("contact", "cycle"):
            path = run / (folder + "-free") / "DATA/trajectory.xyz"
            frame = [[float(x) for x in row.split()[1:]] for row in path.read_text().splitlines()[2:8]]
            shift = [frame[1][k] - frame[0][k] - frame[5][k] + frame[3][k] for k in range(3)]
            shift[0] += radius + 0.002
            coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (x,y,z) in enumerate([[0.,0.,0.], shift],1))
        model = "\n".join(line.rstrip() for line in model.splitlines()).strip() + "\n"
        run_trace(run / (folder + "-" + name), exe, model, copies, 10, coords,
                  templates=source, sites=2)
