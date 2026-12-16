"""Two direct binders sharing a surface and an optional axial partner."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace

VARIANTS = {"base": ("ap2clafcho", 0), "one": ("ap2clafchoeps", 4),
            "four": ("ap2clafchoeps4site", 7)}


def probe(run, exe):
    for tag,(directory,width) in VARIANTS.items():
        folder = root / "sample_inputs/clathrin_pioneer" / directory
        model = (folder / "parms.inp").read_text()
        for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                           ("restartWrite", 10), ("checkPoint", 1)]:
            model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
            assert n == 1
        units = 28*width + (13+59)*5 + 192*8 if width else 40*5 + 8
        run_trace(run / f"{tag}_population", exe, model, 292 if width else 41, 10,
                  templates=folder, units=units)
        few = re.sub(r"(?m)^(    (?:eps|fcho|ap2|clat) : )\d+", r"\g<1>1", model)

        def trial(case, inp, centers, seed=123, extra=None):
            types = (["eps"] if width else []) + ["fcho","ap2","clat"]
            if extra:
                types.insert(types.index(extra), extra)
            assert len(types) == len(centers)
            coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (kind,(x,y,z)) in enumerate(zip(types,centers),1))
            run_trace(run / f"{tag}_{case}", exe, inp, len(types), 10, coords, seed=seed,
                      templates=folder, units=18 + width + ({"fcho": 5, "eps": width, None: 0}[extra]))

        far = ([(-125.,0.,0.)] if width else []) + [(-50.,0.,0.),(20.,0.,0.),(115.,0.,0.)]
        trial("far", few, far)
        wall = far.copy()
        wall[-3:-1] = [(-50.,0.,-245.),(20.,0.,-246.)]
        trial("wall", few, wall)

        def force(text, key, on, off):
            head, rest = text.split(key)
            rest = re.sub(r"onRate3D(?:ka|Macro) = [0-9.]+", f"onRate3Dka = {on}", rest, count=1)
            rest = re.sub(r"offRate(?:kb|Macro) = [0-9.]+", f"offRatekb = {off}", rest, count=1)
            return head + key + rest

        for kind, key, sigma, pos, start, stride, site in [
                ("fcho", "fcho(f2f) +", 1., -3, width, 5, 4),
                ("eps", "eps(c2c) +", 20., 0, 0, width, 1)]:
            if stride == 0:
                continue
            double = few.replace(f"    {kind} : 1", f"    {kind} : 2")
            centers = far.copy()
            centers.insert(pos, (-155., 0., 0.))
            trial(kind+"_far", double, centers, extra=kind)
            frame = (run / f"{tag}_{kind}_far/DATA/trajectory.xyz").read_text().splitlines()
            a, b = [list(map(float, frame[2+start+site+i].split()[1:])) for i in (0, stride)]
            centers[pos if pos == 0 else pos-1] = [
                x+y-z+d for x,y,z,d in zip((-155.,0.,0.), b, a, (sigma+.005,0.,0.))]
            for mode, off in (("held", 0), ("cycle", 1000000000)):
                trial(f"{kind}_{mode}", force(double,key,10000000,off), centers, extra=kind)

        xyz = (run / f"{tag}_far/DATA/trajectory.xyz").read_text().splitlines()[2:20+width]
        xyz = [list(map(float, row.split()[1:])) for row in xyz]
        contacts = [("bridge", "ap2(a2fcho) +", -2, width+9, width+3)]
        if width:
            contacts.append(("pole", "eps(d2uhd) +", 0, width-1, width+2))
            for i in range(1, width-2):
                target = "d2apa" if width == 4 else f"d2{i}apa"
                contacts.append((f"choice{i}",f"eps({target}) +",0,i+1,width+8))
        for case, rule, index, a, b in contacts:
            near = far.copy()
            near[index] = [x+xyz[b][k]-xyz[a][k]+delta
                           for k,(x,delta) in enumerate(zip(far[index],[1.005,0.,0.]))]
            for mode, off in (("held", 0), ("cycle", 1000000000)):
                trial(f"{case}_{mode}", force(few,rule,10000000,off), near)

        for case, off in (("capture", 0), ("escape", 1000000000)):
            fast = force(few,"fcho(f2muh) +",30,off)
            fast = force(fast,"ap2(m2muh) +",30,off)
            trial(case,fast,wall)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
