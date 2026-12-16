"""Short controls for single-type rigid bodies with changing particle counts."""
from pathlib import Path
import re
import shutil
import sys

from point_reference import root, run_trace

CASES = {"both": ("gag_coat/solution", "parms.inp", "gag", 6),
         "birth": ("RefinedGagSphere/R65", "parm_R65.inp", "A", 8)}


def probe(run, exe):
    for tag, (folder, file, kind, width) in CASES.items():
        base = root / "sample_inputs" / folder
        inp = (base / file).read_text()
        if kind == "A":
            tmp = run / "renamed"
            tmp.mkdir()
            shutil.copy(base / "A_R65.mol", tmp / "A.mol")
            base = tmp
            inp = inp.replace("A:2000", "A:2")
        else:
            inp = inp.replace("start parameters", "start parameters\n    checkPoint = 1")
        for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                           ("restartWrite", 10), ("checkPoint", 1)):
            inp, n = re.subn(rf"(?m)^    {key} = [0-9]+ *$", f"    {key} = {value}", inp)
            assert n == 1

        def trial(case, text, n, centers=None):
            coords = None
            if centers:
                coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                                 for i, (x, y, z) in enumerate(centers, 1))
            run_trace(run / f"{tag}_{case}", exe, text, n, 10, coords,
                      templates=base, units=n*width, variable=True)

        trial("random", inp, 2 if tag == "birth" else 1)
        two = inp.replace("gag : 1", "gag : 2")
        far = [(0., 0., 0.), (40., 0., 0.)]
        trial("far", two, 2, far)
        growth = two.replace("0.000033", "0.005").replace("0.00006", "0.05")
        trial("growth", growth, 2)
        rows = (run / f"{tag}_far/DATA/trajectory.xyz").read_text().splitlines()[2:2+2*width]
        xyz = [list(map(float, line.split()[1:])) for line in rows]
        sigma = 1. if tag == "both" else 0.850608
        dx = (sigma + 0.005) * (-1 if tag == "both" else 1)
        near = tuple(a-b+d for a, b, d in zip(xyz[1], xyz[width+1], (40.+dx, 0., 0.)))
        for case, off in (("held", 0), ("cycle", 1000000000)):
            fast = re.sub(r"onRate3Dka += 10\b", "onRate3Dka = 10000000", two, count=1)
            fast = re.sub(r"offRatekb += [0-9.]+", f"offRatekb = {off}", fast, count=1)
            trial(case, fast, 2, [far[0], near])


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
