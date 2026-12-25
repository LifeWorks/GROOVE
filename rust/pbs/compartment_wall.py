"""Inner-wall competitors and independent transfer candidates."""
import csv
from itertools import product
import math

from compartment_groups import frames, physical


def radius(row):
    return math.sqrt(sum(float(x)**2 for x in row[1:]))


def shift(scene, gap):
    # Translate all three bodies together. The most restrictive positive
    # x displacement sets the radial clearance of the nearest center.
    inside = scene[3:]
    dx = min(math.sqrt((400-gap)**2-y*y-z*z)-x for _,x,y,z in inside)
    return [("clat",-401,0,0),("clat",0,-401,0),("clat",0,0,-401)] + [
        (name,x+dx,y,z) for name,x,y,z in inside]


def distances(folder, gap, report):
    for source in ("rs","DATA"):
        for t,pose in frames(folder/source,0).items():
            if t == 0:
                assert abs(400-gap-max(radius(row) for row in pose[24::8])) < 0.002
            for i in range(6):
                body = pose[8*i:8*i+8]
                inside = body[0][0] == "inr"
                margins = [(400-radius(p)) * (1 if inside else -1) for p in body]
                report.writerow([folder.name,source,t,i,body[0][0],f"{margins[0]:.9f}",
                                 f"{min(margins[1:]):.9f}",sum(v < -1e-6 for v in margins[1:])])


def check(root,compare,competing):
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"wall.tsv").open("w") as results, (root/"wall_steps.tsv").open("w") as steps, \
            (root/"wall_centers.tsv").open("w") as centers:
        out,status,radial = [csv.writer(file,delimiter="\t",lineterminator="\n")
                             for file in (results,steps,centers)]
        out.writerow("name case seed separation direction gap result count xyz rng native from_cpp to_cpp".split()+
                     [mode+"_"+key for mode in ("fresh","import","return")
                      for key in ("counts","types","rng","delta")])
        status.writerow("case engine step sides enter exit outside inside radial".split())
        radial.writerow("case engine step id kind center_margin site_margin protruding".split())
        for seed in (1,17,123,832,7,11,29,83):
            isolated = [(name,x,y,0) for name,x in (("clat",445),("inr",0)) for y in (-60,0,60)]
            calibration = compare("held",1,"cal",seed=seed,scene=isolated)
            assert calibration[4] == 1
            rows = frames(root/f"held-{seed}-cal/DATA",0)[0]
            points = [tuple(map(float,r[1:])) for r in rows]
            for case,distance,direction,gap in product(("held","cycle"),(1.05,2.0),("enter","swap"),(1,3,8)):
                scene = shift(competing(points,distance),gap)
                name = f"{case}-{seed}-{distance}-{direction}-{gap}"
                folder = root/name
                row = compare(case,1,distance,direction,seed,scene,label=name)
                print(name,*row[:7],flush=True)
                values = ["na"]*12
                if row[0] in ("same","different"):
                    distances(folder,gap,radial)
                    values = physical(folder,status)
                out.writerow([name,case,seed,distance,direction,gap,*row[:7],*values])
                for f in (results,steps,centers):
                    f.flush()
