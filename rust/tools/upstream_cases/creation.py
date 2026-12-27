"""The original immobile creation control and a split at the same density."""
import csv
import math
import os
import shlex
import subprocess
from runner import CASES, RUN, CPP, invoke, identical

d=RUN/"upstream/benchmarks/nerdss_optimized/regression/creation_placement_crowding"
rust=RUN/"cargo/release/nerdss-rs"
entry=RUN/"tmp/optimized"
entry.write_text("#!/bin/sh\nexec "+shlex.quote(str(rust))+" --nerdss-1.4 \"$@\"\n")
entry.chmod(0o755)
seed=20260810


def stationary(exe, name):
    result=subprocess.run(["bash",d/"check.sh",exe,CASES/name],cwd=RUN,
                          env=dict(os.environ,SEED=str(seed),SIGMA="5.0"),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=480)
    log=result.stdout.decode(errors="replace")
    print(name,result.returncode,log[-650:])
    assert result.returncode==0 and log.rstrip().endswith("PASS")
    data=CASES/name/"DATA"
    rows=list(csv.reader((data/"copy_numbers_time.dat").read_text().splitlines()))
    print(name,"first and last",rows[0],rows[1],rows[-1])
    t,a,b,bound=map(float,rows[-1])
    # Expected source count in nm^3, mol/L, seconds. A zero diffusion
    # exclusion cannot consume any accepted birth.
    mean=100*1e6*1e-24*6.02214076e23*t
    assert t>=.0005998 and a==1000 and bound==0 and abs(b-mean)<5*math.sqrt(mean)
    initial=(data/"initial_crds.xyz").read_text().splitlines()[2:2002]
    final=(data/"final_coords.xyz").read_text().splitlines()[2:]
    if name=="rust":
        assert len(final)==2*(1000+int(b))
        assert initial==final[:len(initial)] and len(initial)==2000
        assert all(line.split()[0]=="B" for line in final[2000:])
    print("PASS",name,"births",int(b),"Poisson mean",mean,"standardized",(b-mean)/math.sqrt(mean))


failures=[]
for exe,name in [(entry,"rust"),(CPP,"cpp")]:
    try:
        stationary(exe,name)
    except (AssertionError,ValueError,OSError) as exc:
        print("FAILED",name,repr(exc))
        failures.append(name)

mode=["--nerdss-1.4","-f",d/"parms.inp","-m",d]
cut=invoke("cut",rust,*mode,"-s",seed,"--until",93,"--export-cpp")/"DATA"
resume=invoke("continue",rust,*mode,"-r",cut/"restart.rsdat",timeout=300)/"DATA"
identical([s/"restart.rsdat" for s in (CASES/"rust/DATA",resume)],"full vs native cut")
again=invoke("reload",rust,"-r",cut/"restart.json","--until",94)
check=invoke("direct",rust,*mode,"-s",seed,"--until",94)
identical([s/"DATA/final_coords.xyz" for s in (again,check)],"JSON vs direct positions")
assert not failures,failures
print("PASS stationary creation and retained stream")
