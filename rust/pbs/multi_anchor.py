"""Three competing anchors on one rigid body in a reflecting box."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

INPUTS = {"legacy": "#pucadyil#/parms.inp", "small": "pucadyil/parms_pucadyil_ka3d.inp",
          "cluster": "clathrin_invitro_invivo/invitro/parms.inp"}


def short_model(path):
    text = path.read_text()
    if "checkPoint" not in text:
        text = text.replace("start parameters", "start parameters\n    checkPoint = 1")
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        text, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", text)
        assert n == 1
    return text


def probe(run, exe):
    for tag, name in INPUTS.items():
        path = root / "sample_inputs" / name
        text = short_model(path)

        def trial(case, inp, z=None, seed=123):
            coords = None if z is None else f"ATOM      1 COM  clat    1       0.000   0.000{z:8.3f}\n"
            run_trace(run / f"{tag}_{case}", exe, inp, 1, 10, coords, seed=seed,
                      templates=path.parent, units=8, variable=case == "growth")

        trial("random", text)
        trial("far", text, 0.)
        z = -491.5 if tag=="small" else -493.
        trial("wall", text, z)
        for mode, off in (("held", 0), ("escape", "1e10")):
            fast = re.sub(r"onRate3Dka = [0-9.]+", "onRate3Dka = 1000", text, count=3)
            fast = re.sub(r"offRatekb = [0-9.]+", f"offRatekb = {off}", fast, count=3)
            for seed in (123, 1, 2, 3):
                trial(f"{mode}{seed}", fast, z, seed)
            if tag == "cluster" and mode=="held":
                for seed in (4,5,6,7,8,9,10,11):
                    trial(f"held{seed}", fast, z, seed)
                # Leave the middle site occupied when the two outer sites release.
                changes = iter(("500000", "0", "500000"))
                partial = re.sub(r"offRatekb = 0", lambda _: "offRatekb = "+next(changes), fast, count=3)
                for seed in (1, 2, 3, 4):
                    trial(f"partial{seed}", partial, z, seed)
    growth = text.replace("0.00000104", "0.0005")
    trial("growth", growth)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
