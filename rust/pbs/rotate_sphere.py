"""Serial controls for rotating rigid bodies inside a spherical boundary."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/gagsphere"


def probe(run, exe):
    model = (BASE / "parms.inp").read_text()
    for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1), ("restartWrite", 10)):
        model, n = re.subn(rf"(?m)^    {key} = .*", f"    {key} = {value}", model)
        assert n == 1
    model = model.replace("start parameters", "start parameters\n    checkPoint = 1")

    def trial(name, count, centers=None, source=model):
        text = source.replace("gag : 200", f"gag : {count}")
        coords = None
        if centers:
            coords = "".join(f"ATOM  {i:5d} COM  gag {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (x, y, z) in enumerate(centers, 1))
        run_trace(run / name, exe, text, count, 10, coords, templates=BASE, sites=5)

    trial("random", 1)
    trial("origin", 1, [(0.,0.,0.)])
    trial("wall", 1, [(66.,0.,0.)])
    trial("pole", 1, [(0.,0.,66.)])
    trial("population", 200)
    # Pin release to the first step after the natural capture at step six.
    trial("release", 200, source=model.replace("1e-2", "1e15"))
    far = [(0.,0.,0.), (40.,0.,0.)]
    trial("far", 2, far)
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:14]
    xyz = [list(map(float, line.split()[1:])) for line in rows]
    for tag, a, b, rate in [("equal", 1, 7, "10"), ("distinct", 5, 10, "0.5")]:
        delta = tuple(x-y+c for x,y,c in zip(xyz[a], xyz[b], far[1]))
        length = sum(v*v for v in delta)**0.5
        near = tuple(v*(1+1.002/length) for v in delta)
        fast = model.replace("onRate3Dka      = " + rate + "\n", "onRate3Dka      = 1e7\n")
        assert fast != model
        trial(tag, 2, [far[0],near], fast)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
