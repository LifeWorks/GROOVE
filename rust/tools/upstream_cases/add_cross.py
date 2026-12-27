"""Use the original solver's cut, additions and seeds from addition.py."""
import csv
import hashlib
import json
import math
import os
from runner import RUN, invoke

source=RUN.parent/(os.environ["ADD_SOURCE"]+".bcm11")/"cases"
rust=RUN/"cargo/release/nerdss-rs"
def doc(d):
    return json.loads(d.read_bytes())
def positions(path):
    return [list(map(float,row.split()[1:])) for row in path.read_text().splitlines()[2:]]

def run(name):
    a=source/("cpp_"+name+"_one_first")
    b=source/("cpp_"+name+"_one_add")
    rust_a=source/("rust_"+name+"_one_first")
    old=a/"DATA/restart.json"
    ref=b/"RESTARTS/restart2000.json"
    assert doc(old)["parameters"]["simItr"]==1999
    print(name,"incoming sha256",hashlib.sha256(old.read_bytes()).hexdigest())
    assert positions(rust_a/"DATA/initial_crds.xyz")==positions(a/"DATA/initial_crds.xyz")
    for p in (rust_a,a):
        print(p.name,"before addition",(p/"DATA/copy_numbers_time.dat").read_text().splitlines()[2:])
    files={p.name:p.read_bytes() for p in b.glob("*.mol")}
    files.update({"restart.json":old.read_bytes(),"add.inp":(b/"add.inp").read_bytes()})
    z=invoke(name,rust,"-r","restart.json","-s","20260811","-a","add.inp","--export-cpp",
             inputs=files,timeout=200)/"DATA"
    start=positions(z/"initial_crds.xyz")
    assert len(start)==600 and start[:300]==positions(a/"DATA/final_coords.xyz")
    # Binding endpoints after adding A(a)+B(b). Check all 10,000 pairs.
    gap=min(math.dist(i,j) for i in start[1:300:3] for j in start[301::3])
    assert gap>1
    print(name,"100 unchanged old poses, minimum A-B interface separation",gap)
    expected=doc(ref)
    candidate=doc(z/"RESTARTS/restart2000.json")
    assert expected["parameters"]["simItr"]==candidate["parameters"]["simItr"]==2000
    x,y=[f["molecules"]["list"] for f in (expected,candidate)]
    assert len(x)==len(y)==201
    for i,(p,q) in enumerate(zip(x,y)):
        assert p["index"]==q["index"]==i and p["molTypeIndex"]==q["molTypeIndex"]
    for label,lo,hi in (("old",1,101),("new",101,201)):
        delta=[math.dist(p["comCoord"],q["comCoord"]) for p,q in zip(x[lo:hi],y[lo:hi])]
        print(name,label,"first motion center gap min/median/max",min(delta),sorted(delta)[50],max(delta))
    def counts(f):
        with (f/"copy_numbers_time.dat").open() as stream:
            return list(csv.reader(stream))
    before,after=counts(b/"DATA"),counts(z)
    assert before[0]==after[0] and before[1]==after[1]
    print(name,"same-source counts",before,after)
    for series in [before,after]:
        for row in series[1:]:
            lipid,aa,am,bb,bm,ax,ab,bx=map(int,row[1:])
            assert lipid+ax+bx==(3755 if name=="box" else 24839)
            assert aa+ab==bb+ab==am+ax==bm+bx==100
    print(name,"same-source conservation, final clock",doc(z/"restart.json")["parameters"]["simItr"])
problems=[]
for name in ("box","sphere"):
    try:
        run(name)
    except (OSError,ValueError,AssertionError,KeyError) as e:
        print("FAILED",name,repr(e)[-410:].replace("\0","?"))
        problems.append(name)
assert not problems,problems
