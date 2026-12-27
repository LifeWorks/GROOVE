"""Apply the optimized transition_matrix_totals check to both solvers."""
import json
import re
from runner import CPP, RUN, TEST, invoke

root=RUN/"upstream/sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D"
rust=RUN/"cargo/release/nerdss-rs"
files={p.name:re.sub(r"(?m)^Name[ \t]*=.*",r"\g<0>\ncountTransition = true\ntransitionMatrixSize = 2",p.read_text())
       for p in root.glob("*.mol")}
files["parms3d.inp"]=re.sub(r"(?m)^[ \t]*nItr[ \t]*=.*","    nItr = 20000",(root/"parms3d.inp").read_text())

def totals(folder):
    table=(folder/"transition_matrix_time.dat").read_text().splitlines()
    steps=json.loads((folder/"restart.json").read_bytes())["parameters"]["lastUpdateTransition"]
    assert len(steps)==2
    frames=[]
    # Preserve repeated timestamps, including the final write.
    for i,s in enumerate(table):
        if s.startswith("transition matrix"):
            sums=[]
            for k,kind in enumerate(("A","R")):
                off=i+1+3*k
                assert table[off].strip()==kind,table[off:off+4]
                grid=[list(map(int,r.split())) for r in table[off+1:off+3]]
                assert len(grid)==2 and all(len(r)==2 for r in grid),grid
                sums.append(sum(map(sum,grid)))
            frames.append(sums)
    print(folder.parent.name,"matrix totals in write order",frames)
    assert frames and all(n%1000==0 for row in frames for n in row)
    print(folder.parent.name,"records",len(frames),"last updates",steps,"totals",frames[-1])
    assert frames[-1]==[n*1000 for n in steps] and any(frames[-1])
    return frames[-1]

def check(tag,exe,opts):
    out=invoke(tag,exe,*opts,"-s","20260810","-f","parms3d.inp",inputs=files,timeout=600)
    result=totals(out/"DATA")
    log=(out/"run.log").read_text(errors="replace")
    for name in "AR":
        assert log.count(f"WARNING: molecule {name} has transitionMatrixSize = 2 but the system holds 1000 copies")==1
    print("PASS",tag,"two template advisories")
    return result
a=check("peer",CPP,[])
b=check("rust",rust,["--nerdss-1.4","--export-cpp"])
print("PASS transition accounting with independent clocks",a,b)

for mode in (False,True):
    out=invoke("creation_"+str(mode),rust,*(["--nerdss-1.4"] if mode else []),"-f",TEST/"gui/parent.inp","--check")
    log=(out/"run.log").read_text()
    assert log.count("WARNING: molecule B is produced by a creation reaction")==int(mode)
    assert "WARNING: molecule A" not in log
print("PASS parent-dependent creation, independent A unchanged, prior mode unchanged")
