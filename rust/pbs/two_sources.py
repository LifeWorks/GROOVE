"""Compare a box with two independent sources and a disabled plane."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/gagLatticeRemodeling/1-initialAssemblyInSolution"


def probe(run, exe):
    model = (BASE / "parm.inp").read_text()
    for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)):
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    def trial(name, text, centers=None):
        coords = None
        if centers:
            coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (kind, (x,y,z)) in enumerate(zip(("gag","pol"), centers), 1))
        run_trace(run / name, exe, text, 2, 10, coords, templates=BASE, units=12, variable=True)

    trial("random", model)
    far = [(0.,0.,0.), (40.,0.,0.)]
    trial("far", model, far)
    trial("wall", model, [(0.,0.,-122.), (40.,0.,-122.)])
    for tag, first, second in (("first","0.12","0"), ("second","0","0.12"), ("both","0.12","0.12")):
        trial(tag, model.replace("0.00006", first).replace("0.000003", second))
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:14]
    xyz = [list(map(float, line.split()[1:])) for line in rows]
    for tag, a, b, sigma in [("equal", 2, 8, 2.213754), ("distinct", 4, 9, 0.417715)]:
        delta = tuple(x-y+c for x,y,c in zip(xyz[a],xyz[b],far[1]))
        length = sum(v*v for v in delta)**0.5
        near = tuple(v*(1+(sigma+0.002)/length) for v in delta)
        fast = model.replace("onRate3Dka = 10.0", "onRate3Dka = 10000000")
        trial(tag, fast, [far[0],near])


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
