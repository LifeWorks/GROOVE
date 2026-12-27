"""Inventory existing digital checkpoints on both model entry paths."""
import json
import math
from statistics import median
import os
from pathlib import Path
from runner import RUN, CASES, RUST, invoke, identical

src = Path(os.environ["GROOVE_ARCHIVES"])
cases = [r.split("\t") for r in (src/"upstream/cases.tsv").read_text().splitlines()
         if r and not r.startswith("#")]
def side_heights():
    # Compute vertical separations directly from the declared theta and
    # phi and the four independent site vectors in the original archive.
    w = json.loads((src/"cases/secretion_kd10/DATA/restart.json").read_bytes())
    sites = w["molTemplates"]["templates"][1]["interfaces"]
    shifts = [0.]
    for i,r in enumerate(w["reactions"]["forward"][1:5]):
        x,y,z = sites[i]["coord"]
        _,ny,nz = r["norm1"]
        l = math.hypot(x,y,z)
        a = r["assocAngles"]
        c,s = math.cos(a["theta1"]),math.sin(a["theta1"])
        vertical = (x*c+(y*nz-z*ny)*s*math.sin(a["phi1"]))/l
        shifts.append((2*l*c-r["bindRadius"])*vertical)
    attached = [m for m in w["molecules"]["list"][1:] if m["interfaceList"][4]["isBound"]]
    pin = median(m["comCoord"][2] for m in attached)
    residuals = [min(abs(m["comCoord"][2]-pin-d) for d in shifts) for m in attached]
    print("SIDE HEIGHTS",len(attached),"shifts",shifts,"max error",max(residuals))
    assert len(attached)==115 and max(residuals)<1e-8
    m = next(m for m in attached if m["bndlist"]==[4])
    group = w["complexes"]["list"][m["myComIndex"]]
    assert group["memberList"] == [m["index"]]
    # Translate a whole attached monomer rigidly off its allowed plane.
    for coord in [group["comCoord"],m["comCoord"],*(i["coord"] for i in m["interfaceList"])]:
        coord[2]-=0.00006
    bad = invoke("bad_side_tip",RUST,"-r","test.json","-s","12345","--until","1999",
                 inputs={"test.json":json.dumps(w)},bad=True)
    assert "invalid attached pose" in (bad/"run.log").read_text()

results = []
for name, _, filename, _, seed in cases:
    root = src/"cases"/name
    archive = root/"DATA/restart.json"
    step = str(json.loads(archive.read_bytes())["parameters"]["simItr"])
    for label, args in [
        ("direct", ["-r",archive]),
        ("dat", ["-r",src/"cases"/(name+"_norm")/"reference.dat"]),
        ("model",["--nerdss-1.4","-f",root/filename,"-m",root,"--import-cpp",archive]),
    ]:
        key = name+"_"+label
        try:
            d = invoke(key,RUST,*args,"-s",seed,"--until",step)
            snap = d/"DATA/restart.rsdat"
            assert snap.stat().st_size
            if label == "model" and name in {"two_site", "unimol_state_change", "secretion_kd10"}:
                # The source ends at nItr-1. Select the inclusive endpoint
                # for one more update, both with and without a native cut.
                end = ["--mpi-inclusive", "--until", str(int(step)+1)]
                full = invoke(key+"_forward", RUST, *args, "-s", seed, *end)
                resumed = invoke(key+"_split", RUST, *args[:-2], "-r", snap, *end)
                identical([p/"DATA/restart.rsdat" for p in (full, resumed)], key+" next step")
            results.append((name,label,step,"ok"))
        except AssertionError as err:
            report = (CASES/key/"run.log").read_text(errors="replace").splitlines()
            message = (report[-1] if report else "no output").replace("\x00","?")[:250]
            print("FAILED",key,message,str(err)[:500])
            results.append((name,label,step,message))
(RUN/"imports.tsv").write_text("model\tpath\tstep\tresult\n"+"".join("\t".join(row)+"\n" for row in results))
side_heights()
assert len(results)==33 and all(row[-1]=="ok" for row in results)
print("PASS original input, JSON and new positional imports on 11 official archives")
