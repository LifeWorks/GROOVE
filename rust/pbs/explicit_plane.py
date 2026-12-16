"""Small serial controls for an explicit surface and two soluble bodies."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

BASE = root / "sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir"
FILES = {"large": "parms.inp", "small": "parms_clath_ap_pip.inp"}


def probe(run, exe):
    for tag, name in FILES.items():
        model = (BASE / name).read_text()
        for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1), ("restartWrite", 10)):
            model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
            assert n == 1
        model = model.replace("timeStep = 0.1\n\n", "timeStep = 0.1\n    checkPoint = 1\n")
        model = re.sub(r"(?m)^(    (?:pip2|ap2|clat) : )\d+", r"\g<1>1", model)
        floor = -500. if tag == "large" else -50.

        def trial(case, inp, centers=None, seed=123, extra=False):
            kinds = ["pip2", "ap2", "clat"] + ["clat"]*extra
            coords = None
            if centers is not None:
                coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                                 for i, (kind,(x,y,z)) in enumerate(zip(kinds, centers),1))
            run_trace(run / f"{tag}_{case}", exe, inp, len(kinds), 10, coords, seed=seed, templates=BASE, units=12+7*extra)

        trial("random", model)
        far = [(-30.,0.,floor), (0.,0.,0.), (30.,0.,0.)]
        trial("far", model, far)
        trial("wall", model, [far[0], (0.,0.,floor+4), (30.,0.,floor+11)])
        rows = (run / f"{tag}_far/DATA/trajectory.xyz").read_text().splitlines()[2:14]
        xyz = [list(map(float, line.split()[1:])) for line in rows]
        poses = [("plane", [(-2.355,-1.699,floor), (0.,0.,floor+1.758), far[2]])]
        for i in range(3):
            near = tuple(a-b+d for a,b,d in zip(xyz[4],xyz[9+i],(31.005,0.,0.)))
            poses.append((f"arm{i+1}", [far[0], far[1], near]))
        for index,(case, pose) in enumerate(poses):
            for mode, off in (("held", 0), ("cycle", 1000000000)):
                rates = iter(10000000 if i==index else 0.0001 for i in range(4))
                fast = re.sub(r"onRate3Dka = [0-9.]+",lambda _:f"onRate3Dka = {next(rates)}",model,count=4)
                fast = re.sub(r"offRatekb = [0-9.]+",f"offRatekb = {off}",fast,count=4)
                trial(f"{case}_{mode}", fast, pose)
        for mode, off in (("held", 0), ("cycle", 1000000000)):
            rates = iter((10000000, 10000000, 0.0001, 0.0001))
            fast = re.sub(r"onRate3Dka = [0-9.]+",lambda _:f"onRate3Dka = {next(rates)}",model,count=4)
            fast = re.sub(r"offRatekb = [0-9.]+",f"offRatekb = {off}",fast,count=4)
            fast = re.sub(r"offRatekb = [0-9.]+", "offRatekb = 0", fast, count=1)
            trial("chain_"+mode,fast,poses[0][1][:2]+[(-3.891,-3.09,floor+11.979)])
        trial("survive", fast, poses[0][1][:2]+[(-3.595,-3.09,floor+11.979)])
        double = model.replace("clat : 1", "clat : 2")
        far = [far[0], (-32., 22., 15.), (0.,0.,0.), (30.,0.,0.)]
        trial("double", double, far, extra=True)
        rows = (run / f"{tag}_double/DATA/trajectory.xyz").read_text().splitlines()[2:21]
        xyz = [list(map(float, line.split()[1:])) for line in rows]
        for i,j in [(1,2),(1,1)]:
            near = tuple(a-b+d for a,b,d in zip(xyz[5+i],xyz[12+j], (31.005,0.,0.)))
            for mode, off in (("held", 0), ("cycle", 1000000000)):
                fast = re.sub(r"onRate3Dka = [0-9.]+", "onRate3Dka = 10000000", double)
                fast = re.sub(r"offRatekb = [0-9.]+", f"offRatekb = {off}", fast)
                trial(f"pair{i}{j}_{mode}", fast, far[:3]+[near], extra=True)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
