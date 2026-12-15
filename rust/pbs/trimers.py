"""Short serial reference for two-site assemblies with distinct species."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

run, exe = (Path(x).resolve() for x in sys.argv[1:])
root = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE"
for label, folder, filename in [
        ("intrinsic", "hetTrimer", "parm_autodiff_hetTri.inp"),
        ("macro", "trimer", "parm_autodiff_hetTri.inp"),
        ("conditional", "trimer", "parm_hetTri.inp")]:
    source = root / folder
    text = (source / filename).read_text()
    for name in ("free", "contact", "cycle", "population"):
        model = text
        for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10).items():
            model, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", model)
            assert n == 1
        model = re.sub(r"(?im)^\s*(transitionWrite|checkPoint)\s*=.*$", "", model)
        model = model.replace("start parameters", "start parameters\n    checkPoint = 1\n    transitionWrite = 1")
        copies = 999 if label=="intrinsic" else 300
        if name != "population":
            copies = 3
            model,n = re.subn(r"(?im)^\s*([ABC])\s*:\s*\d+.*$", r"\n    \1 : 1", model)
            assert n == 3
        coords = None
        if name in ("contact", "cycle"):
            if label=="intrinsic":
                model = re.sub(r"(?im)^\s*onRate3Dka\s*=.*$", "\n    onRate3Dka = 1e7", model)
            model = re.sub(r"(?im)^\s*offRatekb\s*=.*$", "\n    offRatekb = "+("1e9" if name=="cycle" else "0"), model)
            path = run / (label + "-free") / "DATA/trajectory.xyz"
            frame = [[float(x) for x in row.split()[1:]] for row in path.read_text().splitlines()[2:11]]
            shift = [frame[1][k] - frame[0][k] - frame[5][k] + frame[3][k] for k in range(3)]
            shift[0] += 1.002
            coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (kind,(x,y,z)) in enumerate(zip("ABC",[[0.,0.,0.],shift,[40.,40.,40.]]),1))
        model = "\n".join(line.rstrip() for line in model.splitlines()).strip()+"\n"
        run_trace(run / (label+"-"+name), exe, model, copies, 10, coords,templates=source,sites=2)
