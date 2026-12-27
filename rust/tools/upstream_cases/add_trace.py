"""Explain the first displacement in the two existing testAdd continuations."""
from runner import RUN, LEGACY, invoke
import json
import math
import os
import random
import statistics

def positions(path):
    return [list(map(float,row.split()[1:])) for row in path.read_text().splitlines()[2::3]]

def load(p):
    return json.loads(p.read_bytes())["molecules"]["list"]

# Same specified seed, MT initialization and polar variate as src/math.rs.
# Only evaluate uniform offsets for the preselected first soluble A.
def offsets(delta, start=None):
    state=[20260811]
    for i in range(1,624):
        v=state[-1]
        state.append((1812433253*(v^(v>>30))+i)%(1<<32))
    gen=random.Random(0)
    gen.setstate((3,tuple(state+[624]),None))
    u=[2*gen.getrandbits(32)/(1<<32)-1 for _ in range(4096)]
    if start is not None:
        first=start
        while not 0<u[first]**2+u[first+1]**2<1:
            first+=2
        print("polar rejected radii squared",[u[i]**2+u[i+1]**2 for i in range(start,first,2)])
        print("same starting uniform offset",start,"first accepted",first)
    for i,x in enumerate(u[:-1]):
        if start is not None and i!=first:
            continue
        r=x*x+u[i+1]*u[i+1]
        if not 0<r<1:
            continue
        dx=x*math.sqrt(-20*math.log(r)/r)
        if abs(delta[0]-dx)>1e-7:
            continue
        q=i+2
        out=[dx]
        while len(out)<3 and q+1<len(u):
            r=u[q]**2+u[q+1]**2
            if 0<r<1:
                out.append(u[q]*math.sqrt(-20*math.log(r)/r))
            q+=2
        if len(out)==3 and math.dist(out,delta)<1e-7:
            return i
    return None

def cases(key):
    return RUN.parent/(os.environ[key]+".bcm11")/"cases"

for g in ("box","sphere"):
    a=cases("ADD_SOURCE")
    z=cases("ADDED")/g/"DATA"
    expected=a/("cpp_"+g+"_one_add")/"RESTARTS/restart2000.json"
    actual=z/"RESTARTS/restart2000.json"
    start=load(a/("cpp_"+g+"_one_first")/"DATA/restart.json")[1:]
    p=positions(z/"initial_crds.xyz")
    for j,m in enumerate(start):
        p[j]=m["comCoord"]
    assert len(p)==200
    src=a/("cpp_"+g+"_one_add")
    files={p.name:p.read_bytes() for p in src.glob("*.mol")}
    files["restart.json"]=(a/("cpp_"+g+"_one_first")/"DATA/restart.json").read_bytes()
    files["add.inp"]=(src/"add.inp").read_text().replace("nItr = 4000","nItr = 2001")
    matched=invoke(g,LEGACY,"-r","restart.json","-a","add.inp","-s","20260811",inputs=files)/"DATA/restart.json"
    assert json.loads(matched.read_bytes())["parameters"]["simItr"]==2000
    polar=[]
    source_offsets=[]
    zig=[[float(y)*math.sqrt(10) for y in ln.split()] for ln in (RUN/"ziggurat.tsv").read_text().splitlines()]
    for file,who in [(expected,"ziggurat"),(actual,"rust"),(matched,"upstream polar")]:
        moved=load(file)[1:]
        delta=[[x-y for x,y in zip(b["comCoord"],q)] for b,q in zip(moved,p)]
        index=next((i for i,v in enumerate(zig) if math.dist(v,delta[0])<1e-7),None) if who=="ziggurat" else offsets(delta[0])
        print(g,who,"A0 delta",delta[0],"uniform offset",index)
        assert index is not None
        source_offsets.append(index)
        print(g,who,"mean squared displacement (nm^2) old/new",*[statistics.mean(sum(x*x for x in v) for v in group) for group in (delta[:100],delta[100:])])
        print(g,who,"max new B jump (nm) from Rust starting poses",max(math.dist(m["comCoord"],q) for m,q in zip(moved[100:],p[100:])))
        if who=="ziggurat":
            assert offsets(delta[0]) is None
        else:
            assert offsets(delta[0]) is not None
            polar.append((offsets(delta[0]),delta))
    print(g,"polar first uniform offsets",*[p[0] for p in polar])
    print(g,"matching first displacements within 1e-7 nm",sum(math.dist(x,y)<1e-7 for x,y in zip(polar[0][1],polar[1][1])))
    # LEGACY_STREAM also uses four instead of three uniforms per orientation.
    # Report the difference as a diagnostic. Same-mode comparisons use
    # the usual optimized placement in both Rust and upstream.
    print(g,"legacy and optimized offsets equal",polar[0][0]==polar[1][0])
    # A polar draw can start by rejecting pairs. Advance from exactly
    # the offset observed in the ordinary optimized binary. Require all
    # three components of the first displacement to match.
    assert offsets(polar[0][1][0],start=source_offsets[0])==source_offsets[1]
    print("PASS",g,"same-stream first displacement with each solver's Gaussian rule")
