"""Activate old track partners without treating transverse proximity as an axial encounter."""
import csv
from itertools import product
from pathlib import Path
import shutil

from rank_regions import ROOT, digest, invoke, merged, table

base = Path("rust/tests/fixtures/fiber/competition")
modes = ("same","near","remote","far","two","close_two","competition")
near = {"near","remote","close_two"}


def setup(mode,seed):
    folder = ROOT/f"{mode}-{seed}"
    folder.mkdir()
    for k in "ARB":
        shutil.copy(base/(k+".mol"),folder)
    text = (base/"transfer.inp").read_text().replace("restartWrite = 1000000","restartWrite = 1")
    text = text.replace("start parameters","start parameters\n    assocDissocWrite = true")
    a,r,b = [(-1,0,0)],[(1,0,0)],[(0,160,0)]
    if mode in ("near","remote","far"):
        span = {"near":0.5, "remote":100, "far":1}[mode]
        a,r = [(-span,0,0)],[(span,32 if mode=="far" else 1,0)]
    elif mode in ("two","close_two"):
        step = 1 if mode == "close_two" else 32
        a,r = a+[(-1,step,0)],r+[(1,step,0)]
        text = text.replace("A : 1","A : 2").replace("R : 1","R : 2")
    elif mode == "competition":
        b = [(0,0,2)]
    (folder/"model.inp").write_text(text)
    points = [(k,p) for k,items in zip("ARB",(a,r,b)) for p in items]
    (folder/"coords").write_text("".join(f"ATOM  {i:5} COM    {k} {i:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
        for i,(k,(x,y,z)) in enumerate(points,1)))
    for name,on,off in (("activate","1e7","0"),("release","0","1e9"),("on","1e7","0")):
        sigma = "sigma=2\n" if name=="activate" else ""
        (folder/(name+".inp")).write_text(f"start reactions\nA(a)+R(r)<->A(a!1).R(r!1)\nonRate3Dka={on}\noffRatekb={off}\n{sigma}end reactions\n")
    return folder,points


def trial(mode,seed,writer):
    folder,initial = setup(mode,seed)
    parent = invoke(folder,"parent",["-c","coords","-s",str(seed),"--export-cpp"],0)
    native = ["--import-native",parent/"restart.rsdat","-s",str(seed)]
    serial = ["--import-cpp",parent/"restart.dat","-s",str(seed)]
    apply = ["-a","activate.inp"]
    if mode in near:
        msg = "distinct fiber lines"
        invoke(folder,"reject",["-r",parent/"restart.rsdat",*apply],0,expected_error=msg)
        for n in (1,4):
            invoke(folder,"reject"+str(n),native+apply,0,n,expected_error=msg)
        apply += ["--independent-fibers"]
    release = apply+["-a","release.inp"]
    on = release+["-a","on.inp"]
    source = other = parent
    if mode in near:
        invoke(folder,"no-export",["-r",parent/"restart.rsdat",*apply,"--export-cpp"],0,
               expected_error="C++ restart cannot distinguish nearby independent fibers")
    export = [] if mode in near else ["--export-cpp"]
    for tag,edits,end in (("now",apply,0),("held",apply,3),("off",release,6),("end",on,10)):
        a = invoke(folder,tag,["-r",source/"restart.rsdat",*edits,*export],end)
        # The mixed parent is representable until the first axial edit.
        if export or source == parent:
            origin = ["--import-cpp",source/"restart.dat","--cpp-rng",source/"rng_state"]
        else:
            origin = ["-r",other/"restart.rsdat"]
        other = b = invoke(folder,tag+"-serial",origin+edits+export,end)
        for name in ("restart.rsdat","final_coords.xyz","copy_numbers_time.dat"):
            assert (a/name).read_bytes() == (b/name).read_bytes(), (folder,tag,name)
        source = a
    serial_id = digest((source/"restart.rsdat").read_text().splitlines())
    reference = {}
    for tag,src,edits,start,end,n,threads,control in (
            ("cut",native,apply,0,0,4,1,None),
            ("one",native,apply,0,3,1,1,None),
            ("four",serial,apply,0,3,4,1,"one"),
            ("two","cut",apply,0,3,2,2,"one"),
            ("free","one",release,3,6,1,1,None),
            ("switch","four",release,3,6,2,2,"free"),
            ("many","two",release,3,6,4,1,"free"),
            ("tail","free",on,6,10,1,1,None),
            ("busy","switch",on,6,10,4,1,"tail"),
            ("hybrid","many",on,6,10,2,2,"tail")):
        if isinstance(src,str):
            src = ["-r",f"{src}/restart-{start}/manifest"]
        path = invoke(folder,tag,src+edits,end,n,threads,tag in ("four","switch","busy"))
        poses = merged("domains","--ranks",n,path)
        counts = merged("counts",*(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
        trace = {t:0 for t in range(start,end+1)}
        seen = set()
        for p in csv.DictReader(poses,delimiter="\t"):
            t,i = int(p["step"]),int(p["id"])
            kind,(_,y,z) = initial[i]
            assert (t,i) not in seen
            seen.add((t,i))
            if kind == "B":
                continue
            assert (float(p["y"]),float(p["z"])) == (y,z)
            if kind=="A" and p["partner"] != "-":
                other,position = initial[int(p["partner"])]
                if other=="R":
                    assert position[1:] == (y,z)
                    trace[t] += 1
        assert len(seen) == len(initial)*(end-start+1)
        if mode in ("near","remote","far"):
            assert not any(trace.values())
        if start==3:
            assert trace[end]==0
        fields = ("cross","associations","releases","migrated_dimers")
        rows = [r for rank in range(n) for r in table(path/f"events-{rank}.tsv")]
        totals = [sum(int(row[k]) for row in rows) for k in fields]
        if control:
            assert (poses,counts,totals[1:3]) == reference[control], (folder,tag)
        reference[tag] = poses,counts,totals[1:3]
        writer.writerow([mode,seed,tag,n,threads,start,end,len(initial),4 if mode in near else 0,
                         *totals,"".join(map(str,trace.values())),digest(poses),digest(counts),serial_id])
    print(mode,seed,"ok",flush=True)


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"segments.tsv").open("w") as stream:
        writer = csv.writer(stream,delimiter="\t",lineterminator="\n")
        writer.writerow("mode seed stage ranks threads start end size refusals cross formed released migrated axial domains counts serial".split())
        for key in product(modes,(1,123)):
            trial(*key,writer)
            stream.flush()
    rows = table(ROOT/"segments.tsv")
    assert any(int(row["cross"]) and "2" in row["axial"] for row in rows if row["mode"]=="close_two")
