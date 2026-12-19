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
    assert len(rows)%10==0
    result={}
    counts=(path.parent/"copy_numbers_time.dat").read_text().splitlines()[1:]
    kinds={round(float(v[0])*1e7):int(v[8]) for v in (s.split(",") for s in counts)}
    for i in range(0,len(rows),10):
        assert int(rows[i])==8
        t=int(rows[i+1].split()[-1])
        pose=[s.split() for s in rows[i+2:i+10]]
        r=sum(float(v)**2 for v in pose[0][1:])**.5
        if t in kinds:
            assert (r>=400-1e-6 if kinds[t]==0 else r<=400+1e-6),(path,t,kinds[t],r)
        assert result.setdefault(t,pose)==pose
    return result


def test(case,seed):
    path=trace/case
    d=Path(f"{case}-{seed}").resolve()
    d.mkdir()
    for p in [*path.glob("*.mol"),path/"start.txt"]:
        shutil.copy(p,d)
    text=(path/"cpp.inp").read_text().replace("onRate3Dka = 0.0 #units","onRate3Dka = 500 #units")
    text=text.replace("offRatekb = 50.0","offRatekb = 500").replace("compartmentSiteRho = 0.02","compartmentSiteRho = 0.05")
    (d/"in.inp").write_text(text)
    start=["-f","in.inp","-s",str(seed),"-c","start.txt"]
    args=[rust,"-f","in.inp","--serial-neighbors","--export-cpp"]
    assert execute(d,"rs",[rust,*start,"--serial-neighbors","--export-cpp","--out","full"])==0
    ref=frames(d/"full/trajectory.xyz")
    labels=(d/"full/copy_numbers_time.dat").read_text().splitlines()
    if labels[1].split(",")[8]==labels[2].split(",")[8]:
        return None
    assert set(ref)==set(range(11))
    assert float(ref[1][0][1])==(398 if case=="outside3" else 402)
    assert execute(d,"one",[rust,*start,"--serial-neighbors","--export-cpp","--until","1","--out","one"])==0
    for name,opts in [("resume",["-r","one/restart.rsdat"]),
                      ("import",["--import-cpp","one/restart.dat","--cpp-rng","one/rng_state"])]:
        assert execute(d,name,[*args,*opts,"--out",name])==0
        assert (d/name/"restart.rsdat").read_bytes()==(d/"full/restart.rsdat").read_bytes()
    rc=execute(d,"cpp",[cpp,*start])
    restart=d/"reload"
    restart.mkdir()
    for f in ("restart.dat","rng_state"):
        shutil.copy(d/"one"/f,restart)
    rr=execute(restart,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
    row=[case,seed,"interior" if case=="outside3" else "exterior",rc,rr]
    for code,folder,first in [(rc,d,1),(rr,restart,2)]:
        if code:
            row.extend(["NA","NA"])
            continue
        other=frames(folder/"DATA/trajectory.xyz")
        row.append(next((i for i in range(first,11) if other.get(i)!=ref[i]),"-"))
        row.append(next((i for i in range(first,11) if (folder/f"RESTARTS/rng_state{i}").read_bytes()!=
                        (d/f"full/RESTARTS/rng_state{i}").read_bytes()),"-"))
    return row


with open("transmit.tsv","w") as out:
    print("case seed product cpp_rc reload_rc cpp_xyz cpp_rng reload_xyz reload_rng".replace(" ","\t"),file=out)
    for case in ["outside3","inside3"]:
        count=0
        for seed in range(1,129):
            row=test(case,seed)
            if row:
                print(*row,sep="\t",file=out,flush=True)
                assert row[3:]==[0,0,"-","-","-","-"],row
                count+=1
            if count==4:
                break
        assert count==4
