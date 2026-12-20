"""Find first-update transmission seeds in both directions and audit both readers."""
from pathlib import Path
import shutil
import subprocess
import sys

trace,rust,cpp=map(Path,sys.argv[1:])


def execute(d,name,cmd):
    d.mkdir(exist_ok=True)
    with (d/f"{name}.log").open("w") as out:
        rc=subprocess.run(cmd,cwd=d,stdout=out,stderr=out,timeout=50).returncode
    return rc


def frames(path):
    rows=path.read_text().splitlines()
    assert len(rows)%26==0
    out={}
    for j in range(0,len(rows),26):
        assert int(rows[j])==24
        t=int(rows[j+1].split()[-1])
        groups=[tuple(tuple(r.split()) for r in rows[k:k+8]) for k in range(j+2,j+26,8)]
        assert out.setdefault(t,groups)==groups
    return out


def sides(groups):
    return [sum(float(x)**2 for x in p[0][1:]) < 400**2 for p in groups]


def compare(case):
    src=trace/case
    inside=case=="inside3"
    d=Path(case).resolve()
    d.mkdir()
    for p in src.glob("*.mol"):
        shutil.copy(p,d)
    text=(src/"cpp.inp").read_text().replace("onRate3Dka = 0.0 #units","onRate3Dka = 500 #units")
    text=text.replace("offRatekb = 50.0","offRatekb = 500").replace("compartmentSiteRho = 0.02","compartmentSiteRho = 0.05")
    text=text.replace(" : 1\n"," : 3\n")
    (d/"in.inp").write_text(text)
    with (d/"start.txt").open("w") as f:
        for i,y in enumerate((-70.,0.,70.),1):
            x=((398 if inside else 402)**2-y*y)**.5
            name="inr" if inside else "clat"
            print(f"ATOM  {i:5d} COM  {name:4} {i:4d}    {x:8.3f}{y:8.3f}   0.000",file=f)
    opts=["-f","in.inp","--serial-neighbors","--export-cpp"]
    selected=set()
    for seed in range(1,257):
        d=Path(case)/str(seed)
        d=d.resolve()
        d.mkdir()
        for f in [*d.parent.glob("*.mol"),d.parent/"in.inp",d.parent/"start.txt"]:
            shutil.copy(f,d)
        start=["-s",str(seed),"-c","start.txt"]
        assert execute(d,"rs",[rust,*opts,*start,"--out","full"])==0
        ref=frames(d/"full/trajectory.xyz")
        count=sum(s!=inside for s in sides(ref[1]))
        if count<2 or count in selected:
            continue
        selected.add(count)
        assert set(ref)==set(range(11))
        assert execute(d,"one",[rust,*opts,*start,"--until","1","--out","one"])==0
        for name,args in [("resume",["-r","one/restart.rsdat"]),
                          ("import",["--import-cpp","one/restart.dat","--cpp-rng","one/rng_state"])]:
            assert execute(d,name,[rust,*opts,*args,"--out",name])==0
            if name=="resume":
                assert (d/name/"restart.rsdat").read_bytes()==(d/"full/restart.rsdat").read_bytes()
            else:
                # TX1 stores absolute sites, native stores relative offsets.
                def data(folder):
                    return (d/folder/"restart.rsdat").read_text().splitlines()[1:]
                a,b=data("full"),data(name)
                assert a[:2]==b[:2] and a[5:]==b[5:]
                delta=0.
                for x,y in zip(a[2:5],b[2:5]):
                    assert x.split()[:2]==y.split()[:2] and len(x.split())==len(y.split())
                    delta=max(delta,max(abs(float(u)-float(v)) for u,v in zip(x.split(),y.split())))
                assert delta<1e-10,delta
                assert (d/name/"rng_state").read_bytes()==(d/"full/rng_state").read_bytes()
                assert all(ref[t]==r for t,r in frames(d/name/"trajectory.xyz").items())
        for mode in ["fresh","reload"]:
            dest=d/f"{mode}-{seed}"
            dest.mkdir()
            if mode=="fresh":
                for f in [*d.glob("*.mol"),d/"in.inp",d/"start.txt"]:
                    shutil.copy(f,dest)
                cmd=[cpp,"-f","in.inp",*start]
            else:
                for f in ("restart.dat","rng_state"):
                    shutil.copy(d/"one"/f,dest)
                cmd=[cpp,"-r","restart.dat","-s",str(seed)]
            rc=execute(dest,"cpp",cmd)
            print(case,seed,count,mode,rc,flush=True)
            assert rc==0
            other=frames(dest/"DATA/trajectory.xyz")
            steps=range(1 if mode=="fresh" else 2,11)
            def first(fn):
                return next((i for i in steps if fn(i)),"-")
            print(case,seed,count,mode,delta,first(lambda i:other[i]!=ref[i]),
                  first(lambda i:sorted(other[i])!=sorted(ref[i])),
                  first(lambda i:sum(sides(other[i]))!=sum(sides(ref[i]))),
                  first(lambda i:(dest/f"RESTARTS/rng_state{i}").read_bytes()!=(d/f"full/RESTARTS/rng_state{i}").read_bytes()),
                  file=out,flush=True)
            assert all(other[i]==ref[i] and
                       (dest/f"RESTARTS/rng_state{i}").read_bytes()==(d/f"full/RESTARTS/rng_state{i}").read_bytes()
                       for i in steps)
        if len(selected)==2:
            break
    assert selected=={2,3}


with open("multi.tsv","w") as out:
    print("case seed crossings mode tx1_nm order xyz count rng",file=out)
    for case in ("outside3","inside3"):
        compare(case)
