"""Inspect short serial controls with a mobile partner lacking a direct anchor."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_pioneer/fel"
    for name in ("parmsfel.inp", "p.mol", "f.mol"):
        if (folder / name).read_bytes() != (folder.parent / name).read_bytes():
            raise ValueError(f"input copies differ for {name}")
    short = (folder / "parmsfel.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        short, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", short)
        assert n == 1
    run_trace(run / "population", exe, short, 41, 10, templates=folder, units=233)
    run_trace(run / "alternate", exe, short, 41, 10, templates=folder.parent, units=233)
    text = short.replace("f : 13", "f : 1").replace("e : 28", "e : 2")

    def three(case, model, a, b, c):
        coords = "".join(f"ATOM  {i:5d} COM  {kind:>3} {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x,y,z)) in enumerate(zip("fee",(a,b,c)),1))
        run_trace(run / case, exe, model, 3, 10, coords, templates=folder, units=17)

    origin = (0., 0., 0.)
    far = (90., 90., 90.)
    away = (-90., -90., -90.)
    three("far", text, origin, far, away)
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:19]

    def xyz(i):
        return tuple(map(float, rows[i].split()[1:]))

    assert xyz(0) == origin and xyz(5) == far and xyz(11) == away
    cross = [a-b+v+(1.01 if k==0 else 0.) for k,(a,b,v) in enumerate(zip(xyz(4),xyz(8),far))]
    three("near", text, origin, cross, away)
    three("near_self", text, far, origin, (1.01,0.,0.))
    for label, start, centers in (("self","e(cc) +",(far,origin,(1.01,0.,0.))),
                                  ("cross","e(ef) +",(origin,cross,away))):
        for mode, off in (("bound",0),("cycle",1000000000)):
            head,tail=text.split(start)
            tail=tail.replace("onRate3Dka = 100","onRate3Dka = 100000000",1)
            tail=tail.replace("offRatekb = 0.1",f"offRatekb = {off}",1)
            three(f"{label}_{mode}",head+start+tail,*centers)
    plane = text.replace("onRate3DMacro = 14", "onRate3Dka = 10000000")
    plane = plane.replace("offRateMacro = 10", "offRatekb = 0", 1)
    three("capture", plane, (0.,0.,-498.98), far, away)

    # Extend the loop cutoff to include the two tips after the symmetric join.
    loop = (run / "self_bound/short.inp").read_text()
    three("loop", loop.replace("bindRadSameCom = 4", "bindRadSameCom = 36"),
          far, origin, (1.01, 0., 0.))
    # Move the existing two-body encounter toward the plane.
    indirect = (run / "cross_bound/short.inp").read_text()
    indirect = indirect.replace("onRate3DMacro = 14", "onRate3Dka = 10000000")
    indirect = indirect.replace("offRateMacro = 10", "offRatekb = 0", 1)
    for height in (20, 30, 40):
        z = height - 500.
        three(f"indirect{height}", indirect, (0., 0., z),
              (cross[0], cross[1], cross[2]+z), away)


    carry = indirect.replace("timeStep = 1", "timeStep = 2").replace("p : 10000", "p : 6000")
    three("carry", carry, (0., 0., -483.), (cross[0], cross[1], cross[2]-483.), away)

    # First observe the relative orientation of two newly joined pairs.
    def pairs(name, offset, model=loop):
        centers = [far,origin,(1.01,0.,0.),offset,(offset[0]+1.01,*offset[1:])]
        coords = "".join(f"ATOM  {i:5d} COM  {kind:>3} {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x,y,z)) in enumerate(zip("feeee",centers),1))
        run_trace(run / name, exe, model.replace("e : 2", "e : 4"), 5, 10, coords,
                  templates=folder, units=29)
    pairs("separate", away)
    rows = (run / "separate/DATA/trajectory.xyz").read_text().splitlines()[33:62]
    offset = [a-b+v+(1.01 if k==0 else 0.) for k,(a,b,v) in enumerate(zip(xyz(7),xyz(22),away))]
    pairs("gated", offset)
    prefix, tail = loop.split("e(eh,cc!*,ee) +")
    fast = prefix + "e(eh,cc!*,ee) +" + tail.replace("onRate3Dka = 100", "onRate3Dka = 100000000", 1)
    pairs("closure", offset, fast)
    pairs("chain", offset, fast.replace("bindRadSameCom = 4", "bindRadSameCom = 36"))


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
