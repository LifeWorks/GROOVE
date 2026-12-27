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
