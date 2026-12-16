"""Short serial controls for a five-type network with a shared surface."""
from pathlib import Path
import math
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_pioneer/test"
    model = (folder / "parmscross.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    run_trace(run / "population", exe, model, 292, 10, templates=folder, units=2005)
    few = model.replace("f : 13", "f : 1").replace("e : 28", "e : 1")
    few = few.replace("ap2 : 59", "ap2 : 1").replace("clat : 192", "clat : 1")

    def trial(case, inp, centers, seed=123):
        kinds = ["f", "e", "ap2"] + ["clat"] * (len(centers)-3)
        coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x, y, z)) in enumerate(zip(kinds, centers), 1))
        run_trace(run / case, exe, inp, len(centers), 10, coords, seed=seed, templates=folder,
                  units=15 + 8 * (len(centers)-3))

    far = [(-150., 0., 0.), (-70., 0., 0.), (0., 0., 0.), (120., 0., 0.)]
    trial("far", few, far)
    wall = [(-150., 0., -487.), far[1], (0., 0., -491.), far[3]]
    trial("wall", few, wall)

    def intrinsic(text, rule, off=0):
        prefix, tail = text.split(rule)
        tail = re.sub(r"onRate3DMacro = [0-9.]+", "onRate3Dka = 10000000", tail, count=1)
        tail = re.sub(r"offRateMacro = [0-9.]+", f"offRatekb = {off}", tail, count=1)
        return prefix + rule + tail

    def frame(case, size, step=0):
        xyz = (run / case / "DATA/trajectory.xyz").read_text().splitlines()
        start = step * (size+2) + 2
        return [list(map(float, r.split()[1:])) for r in xyz[start:start+size]]

    axial = intrinsic(few, "ap2(m2muh) +")
    fast = axial.replace("timeStep = 3", "timeStep = 1")
    point = [far[0],far[1],(0.,0.,-498.),far[3]]
    trial("anchor", fast, point)
    trial("escape", fast.replace("offRatekb = 0\n", "offRatekb = 1e14\n"), point)
    shared = intrinsic(fast, "f(fl) +")
    close = [(-150., 0., -498.98), far[1], (0., 0., -498.), far[3]]
    trial("shared", shared, close)
    trial("release", shared.replace("offRatekb = 0\n", "offRatekb = 1e14\n"), close)

    xyz = frame("far", 23)
    for case, key, a, b in [("bridge", "ap2(ae) +", 14, 9), ("indirect", "e(ef) +", 4, 8)]:
        near = far.copy()
        near[1] = [xyz[a][k] - xyz[b][k] + far[1][k] + delta
                   for k, delta in enumerate([1.01, 0., 0.])]
        for tag, off in [("join", 0), ("cycle", 1000000000)]:
            trial(case + "_" + tag, intrinsic(few, key, off), near)

    two = few.replace("clat : 1", "clat : 2")
    trial("double", two, far + [(210., 0., 0.)])
    xyz = frame("double", 31)
    for i, j in [(1, 1), (1, 2), (1, 3), (2, 2), (2, 3), (3, 3)]:
        delta = [xyz[15+i][k]-xyz[15][k]-xyz[23+j][k]+xyz[23][k] for k in range(3)]
        if math.hypot(*delta) < 5.1:
            continue
        other = [v*(1 + 5.002/math.hypot(*delta)) + u for v, u in zip(delta, far[3])]
        key = f"clat(cd{i},td1,td2,td3) + clat(cd{j},td1,td2,td3)"
        trial(f"near{i}{j}", two, far + [other])
        for tag, off in [("join", 0), ("cycle", 1000000000)]:
            # Keep all rates of each product in the same units for forced release.
            first, legs = two.split("### CLAT - CLAT IN SOLUTION###")
            legs = legs.replace("onRate3DMacro", "onRate3Dka")
            legs = legs.replace("offRateMacro = 10", f"offRatekb = {off}")
            before, after = legs.split(key)
            after = re.sub(r"onRate3Dka = [0-9.]+", "onRate3Dka = 10000000", after, count=1)
            changed = first + "### CLAT - CLAT IN SOLUTION###" + before + key + after
            trial(f"{tag}{i}{j}", changed, far + [other])

    # A shorter step keeps both partners near the plane for the second visit.
    for i, center in enumerate([(-0.288, 0.869, -488.017), (0.,0.,-491.),
                                (5.276, 0.459, -491.342)], 1):
        key = f"ap2(b2clat,m2muh!*) + clat(td{i})"
        for tag, off in [("held",0), ("break",1000000000)]:
            text = intrinsic(axial, key, off).replace("timeStep = 3", "timeStep = 0.25")
            text = text.replace("offRateMacro = 0.03", f"offRateMacro = {off}")
            trial(f"leg{i}{tag}", text, point[:3] + [center])

    for seed in (1, 2, 3, 4, 123):
        staged = axial.replace("timeStep = 3", "timeStep = 0.1")
        trial(f"seed{seed}", staged, [far[0],far[1],(0.,0.,-491.),far[3]], seed)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
