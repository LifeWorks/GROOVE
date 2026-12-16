"""Run controls for the surface cluster sweep and collinear adapter."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    templates = root / "sample_inputs/clathrin_invitro_invivo/invivo"
    twin = root / "sample_inputs/clathrin_pioneer/macro"
    for name in ("parmsMacroRate.inp", "pip2.mol", "ap2.mol", "clat.mol"):
        if (templates / name).read_bytes() != (twin / name).read_bytes():
            raise ValueError(f"input copies differ for {name}")
    for case, inp in (("macro", "parmsMacroRate.inp"), ("intrinsic", "parms.inp")):
        model = (templates / inp).read_text()
        for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                           ("restartWrite", 10), ("checkPoint", 1)]:
            model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
            assert n == 1
        run_trace(run / case, exe, model, 251, 10, templates=templates, units=1713)
    few = model.replace("ap2 : 59", "ap2 : 1").replace("clat : 192", "clat : 1")

    def trial(name, text, height, center=(100.,0.,0.), seed=123):
        points = [("ap2", (0., 0., height)), ("clat", center)]
        coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x,y,z)) in enumerate(points, 1))
        run_trace(run / name, exe, text, 2, 10, coords, seed=seed, templates=templates, units=11)

    trial("far", few, 0.)
    trial("wall", few, -497.)
    fast = few.replace("timeStep = 3", "timeStep = 0.25")
    fast = fast.replace("onRate3Dka = 0.554", "onRate3Dka = 10000000", 1)
    fast = fast.replace("offRatekb = 1.002", "offRatekb = 0", 1)
    trial("miss", fast, -497.)
    fast = fast.replace("timeStep = 0.25", "timeStep = 1")
    trial("capture", fast, -497.)
    trial("escape", fast.replace("offRatekb = 0\n", "offRatekb = 1e14\n", 1), -497.)

    for i, center in enumerate([(7.371,5.328,-487.9), (3.849,10.783,-488.048),
                                (9.511,10.486,-491.218)], 1):
        for flag in ("true", "false"):
            changed = fast.replace("clusterOverlapCheck = true", f"clusterOverlapCheck = {flag}")
            trial(f"retry{i}_{flag}", changed, -497., center)
    # The serial cluster build counts 32 directed visits and subdivides
    # the step. The ordinary pair sweep only redraws the overlapping pair.
    points = [("ap2", (0.,0.,-497.)), ("clat", (-15.,0.,-488.)),
              ("clat", (8.738, 7.731, -490.372))]
    coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                     for i, (kind, (x,y,z)) in enumerate(points, 1))
    for flag in ("true", "false"):
        changed = fast.replace("clat : 1", "clat : 2")
        changed = changed.replace("clusterOverlapCheck = true", f"clusterOverlapCheck = {flag}")
        run_trace(run / f"prefix_{flag}", exe, changed, 3, 10, coords, seed=5,
                  templates=templates, units=19)
    key = "ap2(b2clat,m2muh!*) + clat(td3)"
    prefix, tail = fast.split(key)
    tail = tail.replace("onRate3Dka = 0.00199", "onRate3Dka = 10000000", 1)
    for case, off in [("held",0), ("cycle",1000000000)]:
        changed = (prefix + key + tail).replace("offRatekb = 0.03", f"offRatekb = {off}")
        trial(case, changed, -497., (5.932,3.960,-485.132))


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
