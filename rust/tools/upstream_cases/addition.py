"""Optimized add_file_restart cases. Keep the two legs in distinct directories."""
from runner import CPP, RUN, invoke
from pathlib import Path
import csv
import hashlib
import json
import re

rust=RUN/"cargo/release/nerdss-rs"
root=RUN/"upstream"
table=root/"benchmarks/nerdss_optimized/regression/add_file_restart/cases.tsv"
problems=[]

def manifest(d):
    files=[p for k in ("DATA","RESTARTS") for p in (d/k).rglob("*") if p.is_file()]
    assert files
    return {str(p.relative_to(d)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}

def check(d,it,columns,live):
    f=d/"DATA"
    with (f/"copy_numbers_time.dat").open() as s:
        r=csv.reader(s)
        header=next(r)
        last=list(r)[-1]
    assert len(header)==len(last)
    assert all((item in header)==(live==200) for item in columns),header
    doc=json.loads((f/"restart.json").read_bytes())
    params=doc["parameters"]
    mol=doc["molecules"]["list"]
    assert params["simItr"]==it and params["numMolTypes"]==live//100+1
    assert len(mol)==live+1 and [m["index"] for m in mol]==list(range(live+1))
    ids=[m["molTypeIndex"] for m in mol]
    assert ids.count(0)==1 and ids.count(1)==100 and ids.count(2)==live-100
    print(d.name,"iteration",it,"species",len(header)-1,"slots",len(mol),
          "units",params["numTotalUnits"],"counts",last[1:])
    assert params["numTotalUnits"]==3*live,params["numTotalUnits"]
    return header

def run(solver,key,folder,n,one,two,adds):
    paths=root/folder
    opts=["--nerdss-1.4","--export-cpp"] if solver=="rust" else []
    exe=rust if solver=="rust" else CPP
    tag=solver+"_"+key
    def load(name,end):
        text=(paths/name).read_text()
        for field in ("nItr","restartWrite") if name=="parms.inp" else ("nItr",):
            text,count=re.subn(r"(?im)^[ \t]*"+field+r"[ \t]*=.*","    "+field+" = "+str(end),text)
            assert count==1
        return text
    files={p.name:p.read_bytes() for p in paths.glob("*.mol")}
    results=[]
    for attempt in ("one","two"):
        a=invoke(tag+"_"+attempt+"_first",exe,*opts,"-f","parms.inp","-s",one,
                 inputs={**files,"parms.inp":load("parms.inp",n)},timeout=170)
        check(a,n-1,adds,100)
        b=invoke(tag+"_"+attempt+"_add",exe,"-r","restart.json","-a","add.inp","-s",two,
                 *(["--export-cpp"] if solver=="rust" else []),
                 inputs={**files,"restart.json":(a/"DATA/restart.json").read_bytes(),
                         "add.inp":load("add.inp",2*n)},timeout=200)
        header=check(b,2*n-1,adds,200)
        results.append((manifest(a),manifest(b)))
    assert results[0]==results[1],tag
    print("MATCH",tag,"two repeated two-leg manifests",*(len(m) for m in results[0]),
          hashlib.sha256(json.dumps(results[0],sort_keys=True).encode()).hexdigest())
    return header

for row in table.read_text().splitlines():
    if not row.strip() or row.startswith("#"):
        continue
    key,folder,n,seed1,seed2,extra=row.split("\t")
    headers=[]
    for solver in ("rust","cpp"):
        try:
            headers.append(run(solver,key,folder,int(n),seed1,seed2,extra.split(",")))
        except (OSError,ValueError,AssertionError,KeyError) as e:
            print("FAILED",key,solver,repr(e)[-350:].replace("\0","?"))
            problems.append(key+"_"+solver)
    if len(headers)==2:
        assert headers[0]==headers[1],headers
assert not problems,problems
print("PASS optimized testAdd box and sphere")
