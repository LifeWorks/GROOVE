"""Explicit plane with two states and a collision that changes state."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/enzyme"


def probe(run, exe):
    model = (BASE / "parms_clat_enzyme.inp").read_text()
    for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)):
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    population = model
    model, n = re.subn(r"(?m)^(    (?:pip2|ap2|clat|syn) : )\d+", r"\g<1>1", model)
    assert n == 4

    def trial(name, text, centers=None):
        coords = None
        if centers:
            coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (kind, (x,y,z)) in enumerate(zip(("pip2","ap2","clat","syn"), centers), 1))
        run_trace(run / name, exe, text, 4, 10, coords, templates=BASE, units=16)

    trial("random", model)
    far = [(0.,0.,-247.), (-60.,0.,0.), (70.,0.,0.), (120.,0.,0.)]
    trial("far", model, far)
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:18]
    xyz = [list(map(float, line.split()[1:])) for line in rows]
    for tag, site, idx in (("switch",15,3), ("plane",3,1)):
        point = tuple(a-b+c+d for a,b,c,d in zip(xyz[1], xyz[site], far[idx], (0.,0.,1.005)))
        centers = far.copy()
        centers[idx] = point
        text = model.replace("onRate3Dka = " + ("50.0" if idx==3 else "10\n"),
                             "onRate3Dka = 10000000\n" if idx==1 else "onRate3Dka = 10000000", 1)
        trial(tag, text, centers)
        if tag == "plane":
            trial("release", text.replace("offRatekb = 1\n", "offRatekb = 1000000000\n", 1), centers)
        else:
            trial("ordinary", model, centers)
            trial("survive", model, far[:3] + [(point[0]+1.5, point[1], point[2])])

    for tag, a, b, idx, rate in [("side", 5, 14, 3, "onRate3Dka = 1  #nm3/us"),
                                ("arm1", 4, 10, 2, "onRate3Dka = 10.1"),
                                ("arm2", 4, 11, 2, "onRate3Dka = 10.1"),
                                ("arm3", 4, 12, 2, "onRate3Dka = 10.1")]:
        point = tuple(x-y+c+d for x,y,c,d in zip(xyz[a],xyz[b],far[idx],(1.005,0.,0.)))
        centers = far.copy()
        centers[idx] = point
        fast = model.replace(rate, "onRate3Dka = 10000000 #")
        assert fast != model
        trial(tag, fast, centers)
    run_trace(run / "population", exe, population, 6410, 10, templates=BASE, units=13930)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
