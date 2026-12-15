"""Capture mixed-dimensional site cases using only the serial executable."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

root = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE/mem_localization"
cases = [
    ("fast", "SmallBox/FastDsol", False),
    ("slow", "SmallBox/SlowDsol", False),
    ("macro", "SmallBox/FastDsol/EL", False),
    ("implicit", "SmallBox/FastDsol/IL", True),
    ("large", "LargeBox/IL", True),
]


def prepare(text, label, mode, implicit, run):
    for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10).items():
        text, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", text)
        assert n == 1
    text = text.replace("start parameters", "start parameters\n    checkPoint = 1")
    rods = 665 if label == "large" else 100
    sites = 0 if implicit else 3755
    if mode != "population":
        rods = 1
        sites = 0 if implicit else 1
        for kind in ("AB" if implicit else "ABM"):
            text, n = re.subn(rf"(?im)^\s*{kind}\s*:\s*\d+.*$", f"\n    {kind} : 1", text)
            assert n == 1
    coords = None
    if mode not in ("free", "population"):
        bulk = mode.startswith("pair")
        needle = "A(a) + B(b)" if bulk else "A(m) + M(m)"
        start, sep, tail = text.partition(needle)
        assert sep
        off = 1e9 if mode.endswith("cycle") else 0.
        tail = re.sub(r"(?im)^\s*onrate3d(ka|macro)\s*=.*$", "\n    onRate3Dka = 1e7", tail, count=1)
        tail = re.sub(r"(?im)^\s*offrate(kb|macro)\s*=.*$", f"\n    offRatekb = {off}", tail, count=1)
        text = start + sep + tail
        path = run / (label+"-free") / "DATA/trajectory.xyz"
        rows = [[float(x) for x in row.split()[1:]] for row in path.read_text().splitlines()[2:8]]
        floor = -2500. if label == "large" else -376.
        if bulk:
            shift = [rows[1][k]-rows[0][k]-rows[4][k]+rows[3][k] for k in range(3)]
            shift[0] += 1.002
            pos = [[0.,0.,0.], shift, [50.,50.,floor]]
        else:
            leg = [rows[2][k]-rows[0][k] for k in range(3)]
            pos = [[-leg[0],-leg[1],floor+1.003-leg[2]],[50.,50.,0.],[0.,0.,floor]]
        coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i,(kind,(x,y,z)) in enumerate(zip("AB" if implicit else "ABM",pos),1))
    text = "\n".join(line.rstrip() for line in text.splitlines()).strip()+"\n"
    return text, 2*rods+sites, 6*rods+2*sites, coords


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in ("free", "population", "pair", "paircycle", "mem", "memcycle"):
        for label, folder, implicit in cases:
            if mode not in ("free", "population") and label not in ("fast", "implicit"):
                continue
            source = root / folder
            model, copies, units, coords = prepare((source / "parms.inp").read_text(), label, mode, implicit, run)
            run_trace(run / (label+"-"+mode),exe,model,copies,10,coords,templates=source,units=units)
