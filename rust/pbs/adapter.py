"""Serial controls for an anchored adapter and conditional rigid partner."""
from pathlib import Path
import math
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    templates = root / "sample_inputs/clathrin_pioneer/ap2cla"
    model = (templates / "parms.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    run_trace(run / "population", exe, model, 24, 10, templates=templates, units=138)
    few = model.replace("ap2 : 18", "ap2 : 1").replace("clat : 6", "clat : 1")

    def trial(name, text, height, seed=123):
        coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{0.:8.3f}{z:8.3f}\n"
                         for i, (kind, x, z) in enumerate([("ap2", 0., height), ("clat", 70., 0.)], 1))
        run_trace(run / name, exe, text, 2, 10, coords, seed=seed, templates=templates, units=13)

    trial("far", few, 0.)
    trial("wall", few, -246.)
    fast = few.replace("onRate3Dka = 5\n", "onRate3Dka = 30\n", 1)
    trial("capture", fast, -246.)
    trial("later", fast.replace("onRate3Dka = 30\n", "onRate3Dka = 15\n", 1), -246.)
    trial("escape", fast.replace("offRatekb = 1.002", "offRatekb = 1000000000"), -246.)

    # Exercise the free-solution leg rates separately from the attached adapter.
    triple = few.replace("clat : 1", "clat : 2")

    def pair(name, text, center):
        xyz = [[-100., 0., 0.], [0., 0., 0.], center]
        coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x,y,z)) in enumerate(zip(("ap2", "clat", "clat"), xyz), 1))
        run_trace(run / name, exe, text, 3, 10, coords, templates=templates, units=21)

    pair("triple", triple, [80., 0., 0.])
    rows = (run / "triple/DATA/trajectory.xyz").read_text().splitlines()[2:23]
    xyz = [list(map(float, row.split()[1:])) for row in rows]
    for a in range(1, 4):
        for b in range(a, 4):
            leg = [xyz[5+a][k] - xyz[13+b][k] + xyz[13][k] for k in range(3)]
            delta = 1 + 5.002 / math.hypot(*leg)
            center = [v * delta for v in leg]
            key = f"clat(cd{a},td1,td2,td3) + clat(cd{b},td1,td2,td3)"
            prefix, suffix = triple.split(key)
            suffix = re.sub(r"onRate3Dka = [0-9.]+", "onRate3Dka = 10000000", suffix, count=1)
            for tag, off in [("join", 0), ("cycle", 1000000000)]:
                text = (prefix + key + suffix).replace("offRatekb = 10", f"offRatekb = {off}")
                pair(f"{tag}{a}{b}", text, center)
    # A shorter step reduces the motion between capture and the next visit.
    slow = fast.replace("timeStep = 3", "timeStep = 0.1")
    slow = slow.replace("onRate3Dka = 30\n", "onRate3Dka = 1000\n", 1)
    for seed in (1, 2, 3, 4, 5, 6, 7, 8, 123):
        trial(f"seed{seed}", slow, -247.5, seed)
    # The near encounter changes draw order relative to the far control.
    # These starting centers leave each target just outside its radius at step one.
    centers = [(2, 3.169, -1.253, -238.978), (3, 1.033, -2.364, -244.026),
               (1, -1.679, 4.511, -239.072)]
    for i, (seed, x, y, z) in enumerate(centers, 1):
        coords = ("ATOM      1 COM  ap2     1       0.000   0.000-247.500\n"
                  f"ATOM      2 COM  clat    2    {x:8.3f}{y:8.3f}{z:8.3f}\n")
        key = f"ap2(b2clat,m2muh!*) + clat(td{i})"
        prefix, suffix = slow.split(key)
        suffix = suffix.replace("onRate3Dka = 1\n", "onRate3Dka = 10000000\n", 1)
        for tag, off in [("held", 0), ("break", 1000000000), ("gated", 0)]:
            text = (prefix + key + suffix).replace("offRatekb = 0.03", f"offRatekb = {off}")
            if tag == "gated":
                text = text.replace("onRate3Dka = 1000\n", "onRate3Dka = 1\n", 1)
            run_trace(run / f"arm{i}{tag}_{seed}", exe, text, 2, 10, coords,
                      seed=seed, templates=templates, units=13)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
