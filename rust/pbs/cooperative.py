"""Collect independent C++ traces of the three-site conditional model."""
from pathlib import Path
import sys

from point_reference import run_trace

run, exe = (Path(x).resolve() for x in sys.argv[1:3])
templates = run / "original"
original = (templates / "parms.inp").read_text()
model = original.replace("    transitionWrite = 1\n", "")
model = model.replace("    nItr = 2\n", "    nItr = 11\n").replace("clat : 100", "clat : 2")
model = "\n".join(line.rstrip() for line in model.splitlines()).rstrip() + "\n"
run_trace(run / "population", exe, model.replace("clat : 2", "clat : 100"), 100, 10, templates=templates, sites=3)
run_trace(run / "free", exe, model, 2, 10, templates=templates, sites=3)
rows = (run / "free/DATA/trajectory.xyz").read_text().splitlines()[2:10]
points = [[float(x) for x in row.split()[1:]] for row in rows]
for case, other, off in [("same", 1, "0"), ("distinct", 2, "0"), ("cycle", 1, "1e9")]:
    shift = [points[1][k] - points[0][k] - points[4 + other][k] + points[4][k] for k in range(3)]
    shift[0] += 1.002
    coords = "".join(f"ATOM  {i:5} COM  clat {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                     for i, (x, y, z) in enumerate([[0., 0., 0.], shift], 1))
    changed = model.replace("onRate3Dka = 0.00332", "onRate3Dka = 1e7")
    changed = changed.replace("offRatekb = 1.00022", "offRatekb = " + off)
    run_trace(run / case, exe, changed, 2, 10, coords, templates=templates, sites=3)
