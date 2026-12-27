"""Placement invariants against the fixed upstream regressions."""
import math
import os
import shlex
import subprocess
import sys
from runner import CPP, RUST, RUN, CASES, identical, invoke

reg = RUN/"upstream/benchmarks/nerdss_optimized/regression/startup_overlap"
mode = ["--nerdss-1.4"]
entry = RUN/"tmp/optimized"
entry.write_text("#!/bin/sh\nexec "+shlex.quote(str(RUST))+" --nerdss-1.4 \"$@\"\n")
entry.chmod(0o755)
failures = []
for name in ("per_pair","starting_states","cpp_file_direction","file_direction","vicinity_gate"):
    folder = reg/name.removeprefix("cpp_")
    binary = CPP if name.startswith("cpp_") else entry
    cmd = (["bash",folder/"check.sh"] if name=="vicinity_gate" else
           [sys.executable,"-B",folder/"check.py"])
    env = os.environ.copy()
    env.pop("SEEDS", None)
    if name=="file_direction":
        # Seed 1 includes two centers outside the domain. Replay all
        # six of its PDBs explicitly below, with the physical wall check.
        env["SEEDS"]="2 3"
    result = subprocess.run([*cmd,binary,CASES/name],cwd=RUN,stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT,timeout=150,env=env)
    log = result.stdout.decode(errors="replace")
    (RUN/(name+".log")).write_text(log)
    print("UPSTREAM",name,result.returncode,log[-420:])
    if result.returncode or not log.rstrip().endswith("PASS"):
        failures.append(name)


def run(name, model, seed, text, *args, coords="", bad=False):
    kwargs={"case.inp":text}
    if coords:
        args=(*args,"-c","positions.csv")
        kwargs["positions.csv"]=coords
    return invoke(name,RUST,*mode,"-f","case.inp","-m",reg/model,"-s",seed,*args,
                  inputs=kwargs,bad=bad)


def placed(d):
    xyz=(d/"DATA/initial_crds.xyz").read_text().splitlines()[2:]
    return [(tuple(map(float,c.split()[1:])),tuple(map(float,s.split()[1:])))
            for c,s in zip(xyz[0::2],xyz[1::2]) if not c.startswith("EMTY")]


def relocation():
    # Check geometry directly. The old script additionally parses the
    # reference's progress messages and accepts two overlapping fixed rows.
    name="replaced_recheck"
    text=(reg/name/"parms.template").read_text()
    for key,value in {"NP":120,"NQ":20,"BOX":30,"SIGMA":2}.items():
        text=text.replace("@"+key+"@",str(value))
    ref=placed(run("start",name,1,text))
    assert len(ref)==140
    fixed=[tuple(round(x,3) for x in p) for p,_ in ref[120:]]
    coords="name,x,y,z\n"+"".join("P,%s,%s,%s\n"%xyz for xyz in fixed)
    moved=placed(run("moved", name,1,text,coords=coords))
    assert [p for p,_ in moved[:20]]==fixed
    assert moved[20:120]==ref[20:120]
    assert all(a[0]!=b[0] for a,b in zip(moved[120:],ref[120:]))
    smallest=min(math.dist(i,j) for _,i in moved[:120] for _,j in moved[120:])
    assert smallest>=2.,smallest
    print("PASS rechecked 20 moved Q, 20 fixed P and 100 unchanged P, minimum pq",smallest)
    bad=run("fixed_conflict",name,7,text.replace("P : 120","P : 1").replace("Q : 20","Q : 1"),
            coords="name,x,y,z\nP,10,10,10\nQ,10,10,10\n",bad=True)
    assert "overlap" in (bad/"run.log").read_text().lower()


def limit():
    name="pass_cap"
    text=(reg/name/"parms.inp").read_text()
    for out,size,pos in (("full","1.5",""),("center","3","name,x,y,z\nP,0,0,0\n")):
        bad=run(out,name,7,text.replace("@BOX@",size),coords=pos,bad=True)
        assert "50 passes" in (bad/"run.log").read_text()
        assert not (bad/"DATA/restart.rsdat").exists()
    run("room",name,7,text.replace("@BOX@","200"))
    print("PASS finite failure on both impossible placements and valid room control")


def replay():
    model="per_pair"
    text=(reg/model/"parms.inp").read_text().replace("nItr = 1","nItr = 4")
    full=run("arms_full",model,1,text)
    cut=run("arms_cut",model,1,text,"--until","1","--export-cpp")/"DATA"
    back=invoke("arms_back",RUST,*mode,"-f","case.inp","-m",reg/model,"-r",cut/"restart.rsdat",
                inputs={"case.inp":text})
    identical([d/"DATA/restart.rsdat" for d in (full,back)],"single-arm native continuation")
    invoke("arms_json",RUST,"-r",cut/"restart.json","--until","1")


def wall():
    def rows(d):
        return [tuple(map(float,row.split()[1:])) for row in
                (d/"DATA/initial_crds.xyz").read_text().splitlines()[2:]]
    folder="file_direction"
    base=CASES/"cpp_file_direction/seed_1"
    ref=rows(base/"reference")
    for source in sorted(base.glob("file_*")):
        name=source.name
        xyz=(source/"coords.pdb").read_text()
        center=tuple(map(float,xyz.split()[-3:]))
        outside=any(abs(v)>50 for v in center)
        assert outside==(name in ("file_Q_q","file_Q_s"))
        model=reg/folder
        result=invoke("one_"+name,RUST,*mode,"-f","parms.inp","-m",model,"-s",1,
                      "-c","coords.pdb",inputs={"parms.inp":(model/"parms.inp").read_text(),
                                               "coords.pdb":xyz},bad=outside)
        saved=rows(source)
        peak=max(abs(v) for pos in saved for v in pos)
        if outside:
            assert "outside box" in (result/"run.log").read_text() and peak>50
            print("PASS expected rejection",name,"center",center,"upstream max",peak)
            continue
        fixed=0 if name.startswith("file_P") else 2
        mobile=2-fixed
        frame=rows(result)
        assert frame[fixed]==center and all(abs(v)<=50 for pos in frame for v in pos)
        assert (frame[mobile]!=ref[mobile])==(saved[mobile]!=ref[mobile])==(name[-1]!="r")
        print("PASS seed 1",name,"fixed center and mobile decision",frame[mobile]!=ref[mobile])
    assert len(list(base.glob("file_*")))==6
    here=CASES/"one_file_Q_r"
    given=(-6.902,47.598,24.120)
    p=rows(here)
    assert p[2]==given and all(abs(v)<=50 for xyz in p for v in xyz),p
    for a,b,dist in [(2,3,.5),(2,4,.5),(2,5,3),(3,4,math.sqrt(.5)),(3,5,3.5),(4,5,math.sqrt(9.25))]:
        assert abs(math.dist(p[a],p[b])-dist)<3e-6
    text=(reg/folder/"parms.inp").read_text()
    repeat=run("wall_repeat",folder,1,text,coords="name,x,y,z\nQ,-6.902,47.598,24.120\n")
    identical([d/"DATA/initial_crds.xyz" for d in (here,repeat)],"supplied center PDB vs CSV")
    bad=run("outside",folder,1,text,coords="name,x,y,z\nQ,0,50.01,0\n",bad=True)
    assert "outside box" in (bad/"run.log").read_text()
    cpp=rows(CASES/"cpp_file_direction/seed_1/file_Q_r")
    print("PASS seed 1 fixed Q, rigid distances, external center rejection, max abs y",
          max(abs(q[1]) for q in p),"upstream",max(abs(q[1]) for q in cpp))


for fn in (relocation,limit,replay,wall):
    try:
        fn()
    except (AssertionError,OSError,ValueError) as e:
        print("FAILED",fn.__name__,repr(e)[:700])
        failures.append(fn.__name__)
assert not failures, failures
print("PASS optimized placement and single-arm restart")
