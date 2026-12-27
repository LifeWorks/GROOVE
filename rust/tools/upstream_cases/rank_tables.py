"""Audit the rank files against the deterministic writer and serial replay."""
import collections
import csv
import re
import runner
from runner import invoke, RUN, identical

runner.MPI=RUN/"cargo/release/nerdss-rs-mpi"
rust=runner.MPI.with_name("nerdss-rs")
args=["--nerdss-1.4","-f","parms.inp"]
ranks=[0,1]

def files():
    root=RUN/"upstream/sample_inputs/VALIDATE_SUITE/hetTrimer"
    text=(root/"parm_autodiff_hetTri.inp").read_text()
    text=re.sub(r"(?m)^[ \t]*nItr\s*=.*","    nItr = 1000",text)
    text=re.sub(r"(?m)^[ \t]*(restartWrite|checkPoint|rngwrite|timeWrite|transitionWrite|pdbWrite|trajWrite|assocDissocWrite)[ \t]*=.*\n","",text)
    text=text.replace("end parameters","""    restartWrite = 0
    checkPoint = 500
    timeWrite = 100
    transitionWrite = 200
    pdbWrite = -1
    trajWrite = -1
    assocDissocWrite = true
end parameters""")
    text=re.sub(r"(?m)^([ \t]*onRate3Dka[ \t]*=.*)",r"\1\n    observeLabel = AB",text,count=1)
    return {"parms.inp":text,**{p.name:p.read_bytes() for p in root.glob("*.mol")}}

def event_blocks(lines):
    data={}
    for row in lines:
        key,raw=row.rsplit(": ",1)
        if key=="time (s)":
            t=raw
            data[t]=collections.Counter()
        else:
            data[t][key]+=int(raw)
    return data

def transitions(lines):
    cells={}
    lifetimes={}
    for row in lines:
        words=row.split()
        if row.startswith("time: "):
            t=row.split()[-1]
        elif row.startswith("transition matrix"):
            matrix=True
        elif row.startswith("lifetime "):
            matrix=False
        elif row.strip() in ("A","B","C"):
            name=row.strip()
            i=0
        elif matrix and words:
            cells[t,name,i]=list(map(int,words))
            i+=1
        elif row.startswith("size of the cluster:"):
            size=row.split(":")[-1]
        elif not matrix:
            lifetimes[t,name,size]=words
    return cells,lifetimes

def read(data,name):
    filename=name+"_time"
    primary=data/(filename+".dat")
    merged=data/"mergeOUT"/primary.name
    assert primary.read_bytes()==merged.read_bytes(),primary
    return [f.read_text().splitlines() for f in
            [merged]+[data/"DATA"/(filename+f"_{r}.dat") for r in ranks]]

def check(data):
    matches=[]
    for name,sep in (("copy_numbers",","),("bound_pair","\t"),("mono_dimer","\t"),("observables",",")):
        full,*parts=[list(csv.reader((l.rstrip() for l in lines),delimiter=sep)) for lines in read(data,name)]
        assert all(rows[0]==full[0] and len(rows)==len(full) for rows in parts)
        for i,row in enumerate(full[1:],1):
            assert all(p[i][0]==row[0] and len(p[i])==len(row) for p in parts)
            for j in range(1,len(row)):
                assert int(row[j])==sum(int(p[i][j]) for p in parts),(name,i,j,row[j])
        if name!="mono_dimer":
            key={"copy_numbers":"A(a1!1).B(b2!1)","bound_pair":"'A,B'","observables":"AB"}[name]
            at=full[0].index(key)
            matches.append([[int(row[at]) for row in r[1:]] for r in [full]+parts])
    assert matches[0]==matches[1]==matches[2]
    print("MATCH",data.parent.name,"four tables, rank AB series",matches[0],flush=True)
    assert max(matches[0][0])>0

    full,*parts=map(event_blocks,read(data,"event_counters"))
    for t,counts in full.items():
        assert counts==sum((p[t] for p in parts),collections.Counter())
    (cells,times),*parts=map(transitions,read(data,"transition_matrix"))
    assert cells and times
    assert all(m.keys()==cells.keys() and v.keys()==times.keys() for m,v in parts)
    for key,row in cells.items():
        rows=[m[key] for m,_ in parts]
        assert all(len(part)==len(row) for part in rows),key
        assert row==[sum(values) for values in zip(*rows)],key
    for key,ts in times.items():
        assert ts==sum((v[key] for _,v in parts),[])
    log,*parts=read(data,"assoc_dissoc")
    assert log and collections.Counter(log)==collections.Counter(sum(parts,[]))
    for lines in [log]+parts:
        order=[int(l.split(",")[0].split(":")[1]) for l in lines]
        assert order==sorted(order)
    print("MATCH",data.parent.name,"events",len(full),"matrix rows",len(cells),
          "lifetime bins",len(times),"log counts",len(log),*[len(p) for p in parts])

# PR 52. If a free state gets two draws, the saturated case changes
# twice in the same step. Cover the exact upstream offset declaration.
sample=RUN/"upstream/sample_inputs/VALIDATE_SUITE/unimol_state_change_reversible"
cycle=(sample/"uni_state_rev.inp").read_text().replace("nItr = 20000","nItr = 5")
cycle=cycle.replace("timeWrite = 100","timeWrite = 1").replace(
    "rate = 1000.0","rate = 1e10").replace("offRatekb = 3000.0","offRatekb = 1e10")
cyc=[]
for label,exe,opts in [("one",rust,[]),("two",runner.MPI,["--rank-output"])]:
    d=invoke("cycle_"+label,exe,*args,*opts,"-m",sample,"-s",123,inputs={"parms.inp":cycle})/"DATA"
    rows=list(csv.DictReader((d/"copy_numbers_time.dat").read_text().splitlines()))
    for field in ("A(ser~P)","B(thr~P)"):
        assert [int(r[field]) for r in rows]==[0,200,0,200,0]
    assert all(int(r["A(tag~P)"])==0 for r in rows)
    cyc.append(d/"restart.rsdat")
identical(cyc,"one change per role serial and MPI")

inputs=files()
a=invoke("mpi",runner.MPI,*args,"--rank-output","-s",1,"--until",500,inputs=inputs,timeout=360)/"DATA"
check(a)
b=invoke("tail",runner.MPI,*args,"--rank-output","-r",a/"restart.rsdat",inputs=inputs,timeout=360)/"DATA"
check(b)
full=invoke("serial",rust,*args,"-s",1,inputs=inputs,timeout=480)/"DATA"
identical([full/"restart.rsdat",b/"restart.rsdat"],"serial and two-rank native split")
for name in ("bound_pair","mono_dimer","observables","copy_numbers","assoc_dissoc"):
    x,y,z=[(d/(name+"_time.dat")).read_bytes().splitlines() for d in (a,b,full)]
    if name=="assoc_dissoc":
        assert x+y==z
    else:
        assert x[0]==y[0]==z[0] and x[-1]==y[1] and x+y[2:]==z,name
print("PASS initial and resumed rank files, serial clocks and bond history")
