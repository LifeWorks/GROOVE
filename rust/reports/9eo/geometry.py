"""Measure the first unequal printed frame from full-precision serial poses."""
import csv
from math import dist
from pathlib import Path
import sys

cases = {
    "box-1.35-1": (317583,4), "sphere-1.35-99": (317585,7),
    "sphere-1.8-832": (317586,9), "sphere-1.8-23": (317586,3),
    "sphere-1.8-99": (317586,7),
}


def poses(folder,step):
    text = (folder/f"RESTARTS/restart{step}.dat").read_text()
    molecules = text.split("#All Molecules")[1].split("#All Complexes")[0]
    coords = [list(map(float,l.split())) for l in molecules.splitlines() if len(l.split())==3 and "." in l]
    assert len(coords)==8 and all(len(x)==3 for x in coords)
    return coords[2:]


def measures(root,solver):
    yield ["case","step","arm","tip_distance","anchor_a","anchor_b","center_ax","max_component_delta"]
    for case,(job,step) in cases.items():
        raw,now = (root/f"{n}.bcm11"/case for n in (job,solver))
        if case.endswith("-99"):
            raw,now = raw,now/"control"
        else:
            raw,now = raw/"change_cut_back",now/"change_direct"
        ref = poses(raw,step)
        for name,points in [("cpp",ref),("rust",poses(now,step))]:
            a,ai,am,b,bi,bm = points
            anchor = (lambda p:p[2]) if case.startswith("box") else (lambda p:dist(p,[0.]*3))
            error = max(abs(u-v) for p,q in zip(points,ref) for u,v in zip(p,q))
            yield [case,step,name,dist(ai,bi),anchor(am),anchor(bm),a[0],error]


if __name__=="__main__":
    writer = csv.writer(sys.stdout,delimiter="\t",lineterminator="\n")
    writer.writerows(measures(Path(sys.argv[1]),int(sys.argv[2])))
