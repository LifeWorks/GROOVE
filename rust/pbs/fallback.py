"""Trace the angle retained when a conditional rule has a zero-rate default."""
from pathlib import Path
import re
import shutil
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/clathrin_pioneer"
CENTERS = [(2, 3.169, -1.253, -488.978), (3, 1.033, -2.364, -494.026),
           (1, -1.679, 4.511, -489.072)]


def probe(run, exe):
    folder = run / "files"
    folder.mkdir()
    for file in ("ap2.mol", "clat.mol", "macro/pip2.mol"):
        shutil.copy(BASE / file, folder)
    text = (BASE / "parmsMacroRate.inp").read_text()
    for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)):
        text, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", text)
        assert n == 1
    few = text.replace("ap2 : 118", "ap2 : 1").replace("clat : 192", "clat : 1")
    run_trace(run / "original", exe, few, 2, 10, templates=folder, units=13)
    rows = (run / "original/RESTARTS/restart1.dat").read_text().splitlines()
    if sum("2.245537" in line for line in rows) != 3 or any("2.46685" in line for line in rows):
        raise ValueError("unexpected retained geometry")
    rates = [float(line) for line in rows if re.fullmatch(r"1[01]\.\d+", line)]
    if max(rates)/min(rates) < 1.1:
        raise ValueError("expected incompatible converted rates")
    # Repeat with the rate-only values from the sibling macro example.
    few = few.replace("onRate3DMacro = 18.18", "onRate3DMacro = 1.818")
    few = few.replace("onRate3DMacro = 9.17", "onRate3DMacro = 0.917")
    run_trace(run / "random", exe, few, 2, 10, templates=folder, units=13)
    for arm, (seed, x, y, z) in enumerate(CENTERS, 1):
        coords = ("ATOM      1 COM  ap2     1       0.000   0.000-497.500\n"
                  f"ATOM      2 COM  clat    2    {x:8.3f}{y:8.3f}{z:8.3f}\n")
        for tag in ("active", "gated", "matched"):
            model = few.replace("timeStep = 3", "timeStep = 0.1")
            model = model.replace("onRate3DMacro = 0.333", "onRate3Dka = " + ("1" if tag=="gated" else "1000"))
            model = model.replace("offRateMacro = 1\n", "offRatekb = 1\n", 1)
            target = f"ap2(b2clat,m2muh!*) + clat(td{arm})"
            pre, post = model.split(target)
            post = post.replace("onRate3DMacro = 0.12", "onRate3Dka = 10000000", 1)
            model = (pre + target + post).replace("offRateMacro = 0.03", "offRatekb = 0")
            model = model.replace("onRate3DMacro = 0.12", "onRate3Dka = 0.2")
            model = model.replace("onRate3DMacro = 0\n", "onRate3Dka = 0\n", 3)
            if tag == "matched":
                model = model.replace("[1.5707963, 2.466852, nan, pi, pi]", "[2.6779450, 2.2455373, pi, 0, pi]")
            run_trace(run / f"{tag}{arm}_{seed}", exe, model, 2, 10, coords, seed=seed, templates=folder, units=13)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
