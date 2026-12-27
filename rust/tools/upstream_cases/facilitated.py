"""Reversible contacts with a nonreacting catalyst site and real site geometry."""
import math
import os
from runner import RUN, RUST, invoke, identical

probe = os.getenv("PROBE") == "1"
rust = RUST if probe else RUN/"cargo/release/nerdss-rs"
reg = RUN/"upstream/benchmarks/nerdss_optimized/regression"
cases = ["bimol_state_change_rates","bimol_state_change"]
mode = ["--nerdss-1.4"]
seed = 20260810


def split(name):
    d=reg/name
    common=[*mode,"-f",d/"parms.inp","-m",d]
    full=invoke(name,rust,*common,"-s",seed,"--until",202)
    cut=invoke(name+"_cut",rust,*common,"-s",seed,"--until",139)
    back=invoke(name+"_back",rust,*common,"-r",cut/"DATA/restart.rsdat","--until",202)
    identical([p/"DATA/restart.rsdat" for p in [full,back]],name+" native cut")
    data=full/"DATA"
    for line in (data/"trajectory.xyz").read_text().splitlines():
        if len(line.split())==4:
            assert all(math.isfinite(float(v)) for v in line.split()[1:])
    print((data/"copy_numbers_time.dat").read_text()[:420])


errors=[]
for name in cases:
    try:
        split(name)
    except (AssertionError,OSError,ValueError) as e:
        errors.append(name)
        print("FAILED",name,str(e)[-520:])
assert not errors, errors


def summarize(label, path, n, steps):
    with (path/"DATA/copy_numbers_time.dat").open() as f:
        rows=list(csv.reader(f))
    assert [s.strip() for s in rows[0][1:]] == ["K(k)","K(kd)","A(a~X)","A(a~Y)","K(kd!1).K(kd!1)"]
    frames=[(float(t),*map(int,v)) for t,*v in rows[1:]]
    assert frames[0]==(0,n,n,200,0,0) and frames[-1][0]>=(steps-1)*1e-7
    assert all(min(row)>=0 and k==n and kd+2*b==n and x+y==200
               for row in frames for t,k,kd,x,y,b in [row])
    y=[r[4] for r in frames]
    assert any(i<j for i,j in zip(y,y[1:])) and any(i>j for i,j in zip(y,y[1:]))
    at=.002 if n==100 else .010
    tail=[r[4] for r in frames if r[0]>=at]
    frac=sum(tail)/len(tail)/200
    print("EQUILIBRIUM",label,"frames",len(frames),"from",at,"samples",len(tail),
          "Y fraction",frac,"expected 0.1667 tolerance 0.04","final",frames[-1])
    assert abs(frac-.1667)<=.04
    assert all(math.isfinite(float(v)) for line in (path/"DATA/trajectory.xyz").read_text().splitlines()
               if len(line.split())==4 for v in line.split()[1:])


def rates(exe, name):
    path=CASES/name
    before=time.monotonic()
    result=subprocess.run(["bash",reg/cases[0]/"check.sh",exe,path],cwd=RUN,
                          env=dict(os.environ,SEED=str(seed)),stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,timeout=950)
    print(name,"elapsed",time.monotonic()-before,result.stdout.decode(errors="replace")[-600:])
    assert result.returncode==0 and b"PASS:" in result.stdout
    summarize(name,path,100,100000)


def displaced():
    d=reg/cases[1]
    start=time.monotonic()
    p=invoke("displaced",rust,*mode,"-f",d/"parms.inp","-m",d,"-s",seed,timeout=950)
    print("displaced elapsed",time.monotonic()-start)
    summarize("displaced",p,30,200000)


if not probe:
    from concurrent.futures import ThreadPoolExecutor
    import csv
    import shlex
    import subprocess
    import time
    from runner import CPP, CASES
    entry=RUN/"tmp/optimized"
    entry.write_text("#!/bin/sh\nexec "+shlex.quote(str(rust))+" --nerdss-1.4 \"$@\"\n")
    entry.chmod(0o755)
    with ThreadPoolExecutor(max_workers=3) as pool:
        jobs=[pool.submit(rates,entry,"rust_rates"),pool.submit(rates,CPP,"cpp_rates"),
              pool.submit(displaced)]
        for job in jobs:
            job.result()
    print("PASS reversible contact rate, mass balances, geometry and native replay")
