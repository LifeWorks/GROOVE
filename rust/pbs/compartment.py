"""C++ controls for motion in a box with a concentric spherical compartment."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/compartment"


def probe(run, exe):
    model = (BASE / "clath_compartment.inp").read_text()
    for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1), ("restartWrite", 10),
                       ("checkPoint", 1)):
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+ *$", f"    {key} = {value}", model)
        assert n == 1
    run_trace(run / "population", exe, model, 100, 10, templates=BASE, units=800)
    for tag, kind in (("inside","clatComp"), ("outside","clat")):
        inp = model.replace("clatComp : 100", f"clatComp : {int(tag=='inside')}")
        inp = inp.replace("clat : 0", f"clat : {int(tag=='outside')}")
        run_trace(run / tag, exe, inp, 1, 10, templates=BASE, units=8)
        folder = BASE
        if tag == "inside":
            folder = run / "short"
            folder.mkdir()
            kind = "inr"
            inp = inp.replace("clatComp", kind)
            (folder / "inr.mol").write_text((BASE / "clatComp.mol").read_text().replace("clatComp",kind))
            (folder / "clat.mol").write_bytes((BASE / "clat.mol").read_bytes())
        for i, x in enumerate([0.,370.,395.,398.] if tag=="inside" else [450.,430.,405.,402.]):
            coords = f"ATOM      1 COM  {kind:<4}    1    {x:8.3f}   0.000   0.000\n"
            dest = run / f"{tag}{i}"
            run_trace(dest, exe, inp, 1, 10, coords, templates=folder, units=8)
            first = (dest / "DATA/trajectory.xyz").read_text().splitlines()[2].split()
            if float(first[1])!=x:
                raise ValueError("C++ ignored the supplied center")


    def pair(case, inp, centers):
        coords = "".join(f"ATOM  {i:5d} COM  inr {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (x, y, z) in enumerate(centers, 1))
        run_trace(run / case, exe, inp, 2, 10, coords, templates=run / "short", units=16)

    double = model.replace("clatComp", "inr").replace("inr : 100", "inr : 2")
    far = [(0., 0., 0.), (50., 0., 0.)]
    pair("double", double, far)
    rows = (run / "double/DATA/trajectory.xyz").read_text().splitlines()[2:18]
    xyz = [list(map(float, line.split()[1:])) for line in rows]
    for j in (1, 2):
        near = tuple(a-b+d for a, b, d in zip(xyz[1], xyz[8+j], (51.005, 0., 0.)))
        for mode, off in (("held", 0), ("cycle", 1000000000)):
            fast = re.sub(r"onRate3Dka = (1.6986|3.3971)", "onRate3Dka = 10000000", double)
            fast = fast.replace("offRatekb = 1.0225", f"offRatekb = {off}")
            pair(f"pair{j}_{mode}", fast, [far[0], near])


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
