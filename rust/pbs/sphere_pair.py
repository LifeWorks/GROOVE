"""Differential probes for soluble point pairs without a surface."""
from pathlib import Path
import sys

from point_reference import root, run_trace

templates = root / "rust/tests/fixtures/pair"
cases = ("random", "ordinary", "bound", "cycle", "edge", "many")


def prepare(name):
    model = (templates / "short.inp").read_text()
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")
    model = model.replace("WaterBox = [939.993,939.993,939.993] #nm", "isSphere = true\n    sphereR = 25")
    if name in ("bound", "edge", "cycle", "many"):
        model = model.replace("988.19", "1e7").replace("99.15", "1e9" if name in ("cycle", "many") else "0")
    n = 3 if name == "many" else 1
    model = model.replace(" : 1", f" : {n}")
    coords = None
    if name != "random":
        y = 24.975 if name == "edge" else 0
        left = -1.1 if name in ("bound", "edge") else -1
        pts = [(label, x, y, 15*(i-1) if n == 3 else 0)
               for label, x in (("A", left), ("R", 1)) for i in range(n)]
        coords = "".join(f"ATOM  {i:5} COM  {label:>3}  {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (label, x, y, z) in enumerate(pts, 1))
    return model, 2*n, coords


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for name in cases:
        model, copies, coords = prepare(name)
        run_trace(run / name, exe, model, copies, 10, coords, templates=templates)
