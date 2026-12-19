"""Compare stock XYZ and MT states, and verify native suffixes independently."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys
import subprocess
import hashlib
import os

run,pairs,plane=map(Path,sys.argv[1:])
binary=run/"cargo/release/nerdss-rs"


def run_pair(inp,d,init,t,n):
    d.mkdir()
    def execute(name,args):
        with (d/(name+".log")).open("w") as log:
            subprocess.run([binary,"-f",inp,"--serial-neighbors",*args,"--out",name],
                           cwd=d,stdout=log,stderr=log,check=True,timeout=600)
    execute("direct",init)
    execute("prefix",[*init,"--until",str(t)])
    execute("suffix",["-r","prefix/restart.rsdat"])
    for f in ("rng_state","restart.rsdat","final_coords.xyz"):
        assert (d/"direct"/f).read_bytes()==(d/"suffix"/f).read_bytes(),(d,f)
    for i in range(t+1,n+1):
        a=d/f"direct/RESTARTS/rng_state{i}"
        if a.exists():
            assert a.read_bytes()==(d/f"suffix/RESTARTS/rng_state{i}").read_bytes()


def frames(file):
    out={}
    with file.open("rb") as f:
        while size:=f.readline():
            step=int(f.readline().split()[-1])
            h=hashlib.sha256()
            for _ in range(int(size)):
                row=f.readline()
                assert row
                h.update(row)
            assert out.setdefault(step,h.digest())==h.digest()
    return out


def compare(dest,src,t,n,period):
    a,b=frames(dest/"trajectory.xyz"),frames(src/"DATA/trajectory.xyz")
    assert set(a)==set(range(t,n+1))
    xyz=[i for i in sorted(a) if a[i]!=b[i]]
    rng=[i for i in range(t+period,n+1,period) if
         (dest/f"RESTARTS/rng_state{i}").read_bytes()!=(src/f"RESTARTS/rng_state{i}").read_bytes()]
    return len(xyz),xyz[0] if xyz else "-",len(rng),rng[0] if rng else "-"


def replay(src):
    *_,seed,target=map(int,src.name.split(":"))
    d=run/src.name
    n=max(10,target+1)
    run_pair(src/"model.inp",d,["-s",str(seed),"-c",src/"start.txt"],target,n)
    return src.name,n,*compare(d/"direct",src,0,n,1)


def plane_trial(t):
    d=run/str(t)
    src=plane/"source"
    ref=src/"RESTARTS"
    run_pair(src/"cpp.inp",d,["--import-cpp",ref/f"restart{t}.dat","--cpp-rng",ref/f"rng_state{t}"],
             (t+100)//2,100)
    return t,100,*compare(d/"direct",src,t,100,10)


with ThreadPoolExecutor(4) as pool,(run/"replays.tsv").open("w") as out:
    print("case\tend\txyz_count\tfirst_xyz\trng_count\tfirst_rng",file=out)
    cases=sorted(f.parent for f in pairs.glob("*/row"))
    assert len(cases)==11
    for row in pool.map(replay,cases):
        print(*row,sep="\t",file=out,flush=True)
    if not os.getenv("PAIRS_ONLY"):
        for row in pool.map(plane_trial,[10,50,90]):
            print(*row,sep="\t",file=out,flush=True)
