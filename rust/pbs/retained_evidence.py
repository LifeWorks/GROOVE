"""Review archived query coverage and the five unequal printed rod trajectories."""
from collections import Counter
import csv
import hashlib
import math
from pathlib import Path
import runpy
import sys

RUN = Path(sys.argv[1])
DATA = Path("rust/reports")


def table(path):
    with (DATA/path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return float(r["rate"]), int(r["index"])


def planar():
    # Reuse the committed comparison and the later solver's table hashes.
    files = [r for r in table("9ua/tables.tsv") if r["job"] == "362312"]
    assert len(files) == 4
    for r in files:
        assert hashlib.sha256((DATA/"9tr"/r["file"]).read_bytes()).hexdigest() == r["sha256"]
    full = {key(r): r for r in table("9hr/comparison.tsv")}
    mesh = {key(r): r for r in table("9hq/plane-grid.tsv")}
    assert len(full) == 1056 and full.keys() == mesh.keys()
    with (DATA/"9tr/rows.tsv").open() as f:
        direct = {(float(k), int(i)): (float(r), float(p)) for k,i,r,p in csv.reader(f, delimiter="\t")}
    assert len(direct) == 994 and direct.keys() <= full.keys()
    usages = Counter()
    cases = Counter()
    lookup = table("9tr/requests.tsv")
    assert len(lookup)==3720
    for q in lookup:
        k = float(q["k"]), int(q["index"])
        assert direct[k] == (float(q["radius"]),float(q["value"]))
        usages[k] += 1
        cases[q["case"],q["leg"]] += 1
    assert sum(n for (c,l),n in cases.items() if c.startswith("original-") and l=="return")==1724
    assert all(n%2==0 for n in cases.values())
    counts = Counter()
    exceptions = set()
    with (RUN/"grid.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("k index radius calls direct direct_error independent_error refinement".split())
        for k,r in sorted(full.items()):
            vals = float(r["rust"]),float(r["refined"])
            ref = abs(float(r["n512"])-float(r["n1024"]))
            radius = float(mesh[k]["radius"])
            assert vals[0] == float(mesh[k]["probability"])
            assert abs(vals[0]-vals[1]) < 1e-9 and ref < 1e-8
            counts[k[0],"calls"] += usages[k]
            counts[k[0],"distinct"] += int(usages[k]>0)
            label = "absent"
            error = "-"
            if k in direct:
                x,p = direct[k]
                assert abs(x-radius)<1e-12
                error = abs(vals[0]-p)
                label = "pass" if error<1.1e-5 else "outside"
                if label == "outside":
                    exceptions.add(k)
            else:
                assert usages[k] == 0 and k[0]==250000
            counts[k[0],label] += 1
            out.writerow([*k,radius,usages[k],label,error,abs(vals[0]-vals[1]),ref])
    print("grid",sorted(counts.items()))
    print("original outside",sorted((k,usages[k]) for k in exceptions))
    assert exceptions == {(247.0475,i) for i in (165,210,215,290)}
    assert counts[250000,"absent"]==62
    original = table("9fp/timeouts.tsv")
    assert len(original)==16 and all(int(r["limit"])==3600 for r in original)
    xyz = table("9tr/frames.tsv")
    parents = table("9tr/parents.tsv")
    assert len(parents)==32 and all(x["native"]==x["imported"]=="1" and x["return"]=="0" and x["missing"]=="-" for x in parents)
    assert len(xyz)==224 and all(x["native"]==x["return"]=="1" and x["cpp_sha256"]==x["rust_sha256"] for x in xyz)
    print("timeouts",len(original),"diagnostic returns",len(parents),"xyz",len(xyz))


def angles(a, b):
    return sum(x*y for x,y in zip(a,b))/(math.hypot(*a)*math.hypot(*b))


def vector(a,b):
    return tuple(x-y for x,y in zip(a,b))


def geometry():
    # Preserve full coordinates and verify the earlier published measurements.
    tools = runpy.run_path(str(DATA/"9eo/geometry.py"))
    old = table("9eo/geometry.tsv")
    assert len(old)==10 and len(table("9eo/corrected.tsv"))==32
    with (RUN/"constraints.tsv").open("w") as f, (RUN/"poses.tsv").open("w") as p:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        raw = csv.writer(p,delimiter="\t",lineterminator="\n")
        raw.writerow("case step writer site x y z".split())
        out.writerow("case step writer tip_distance anchor_a anchor_b parallel_cosine a_bond_cosine b_bond_cosine center_x max_delta".split())
        for case,(job,t) in tools["cases"].items():
            for tag,number in [("cpp",job),("rust",317599)]:
                root = RUN.parent/(str(number)+".bcm11")/case
                if case.endswith("-99"):
                    path = root if tag=="cpp" else root/"control"
                else:
                    path = root/("change_cut_back" if tag=="cpp" else "change_direct")
                points = tools["poses"](path,t)
                a,ai,am,b,bi,bm=points
                for name,xyz in zip("A Ai Am B Bi Bm".split(),points):
                    raw.writerow([case,t,tag,name,*xyz])
                if tag=="cpp":
                    reference=points
                peak = max(abs(x-y) for v,w in zip(points,reference) for x,y in zip(v,w))
                bond = vector(bi,ai)
                l,r=vector(ai,am),vector(bi,bm)
                anchor = (lambda v:v[2]) if case.startswith("box") else (lambda v:math.dist(v,[0.,0.,0.]))
                d = math.dist(ai,bi)
                measured = [d,anchor(am),anchor(bm),a[0],peak]
                before=next(x for x in old if x["case"]==case and x["arm"]==tag)
                assert measured==[float(before[k]) for k in ("tip_distance","anchor_a","anchor_b","center_ax","max_component_delta")]
                cosines=[angles(l,r),angles(l,bond),angles(r,bond)]
                out.writerow([case,t,tag,*measured[:3],*cosines,*measured[3:]])
                if case.endswith("-99"):
                    if tag=="rust":
                        assert peak<4e-10 and reference[0][0]<42.2887765<a[0]
                    continue
                if tag=="rust":
                    assert abs(d-1)<1e-12 and abs(cosines[0]-1)<1e-12 and max(map(abs,cosines[1:]))<1e-12
                    if case.startswith("box"):
                        assert am[2]==bm[2]
                    else:
                        assert max(abs(anchor(v)-70) for v in (am,bm))<1e-12
                elif case.startswith("box"):
                    prior=tools["poses"](path,t-1)
                    gap=abs(prior[1][2]-prior[4][2])
                    assert abs(math.hypot(1,gap)-d)<1e-12
                    print("plane prior gap",gap,"span",d)
    print("reconstructed 5 first differences, 10 poses")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    planar()
    geometry()
