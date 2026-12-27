"""Explain the first displacement in the two existing testAdd continuations."""
from runner import RUN
from pathlib import Path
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
def offsets(delta):
    state=[20260811]
    for i in range(1,624):
        v=state[-1]
        state.append((1812433253*(v^(v>>30))+i)%(1<<32))
    gen=random.Random(0)
    gen.setstate((3,tuple(state+[624]),None))
    u=[2*gen.getrandbits(32)/(1<<32)-1 for _ in range(4096)]
    for i,x in enumerate(u[:-1]):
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
    for file,who in [(expected,"cpp"),(actual,"rust")]:
        moved=load(file)[1:]
        delta=[[x-y for x,y in zip(b["comCoord"],q)] for b,q in zip(moved,p)]
        print(g,who,"A0 delta",delta[0],"uniform offset",offsets(delta[0]))
        print(g,who,"mean squared displacement (nm^2) old/new",*[statistics.mean(sum(x*x for x in v) for v in group) for group in (delta[:100],delta[100:])])
        print(g,who,"max new B jump (nm) from Rust starting poses",max(math.dist(m["comCoord"],q) for m,q in zip(moved[100:],p[100:])))
        assert offsets(delta[0]) is not None
