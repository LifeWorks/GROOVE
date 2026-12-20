"""Locate the first axial divergence using printed coordinates, occupancy and GSL."""
import csv
from pathlib import Path
import shutil
import subprocess

root = Path.cwd().parent
fixture = Path("rust/tests/fixtures/fiber")
rust = root / "cargo/debug/nerdss-rs"
cpp = root / "cpp"
cases = {"double":([-81.,79.],[-79.,81.]), "triple":([-2.,2.],[0.]),
         "mirror":([0.],[-2.,2.]), "chain":([-3.,1.],[-1.,3.]),
         "dense":([-7.,-3.,1.,5.],[-5.,-1.,3.,7.])}


def positions(xs):
    lines = (fixture / "contact.txt").read_text().splitlines()
    return "".join(f"{row[:30]}{x:8.3f}{row[38:]}\n" for row,group in zip(lines,xs) for x in group)


def frames(path,n):
    lines = path.read_text().splitlines()
    size = 2*n+2
    data = {}
    for start in range(0,len(lines),size):
        step = int(lines[start+1].split()[-1])
        data[step] = [tuple(map(float,line.split()[1:])) for line in lines[start+2:start+size]]
        assert len(data[step])==size-2
    return data


def copies(path):
    with path.open() as f:
        rows=list(csv.reader(f))[1:]
        return [int(row[-1]) for row in rows]


def validate_positions(directory,step,n):
    # Every output is a point with one site. Reject overlaps between
    # compatible free sites, without imposing exclusions on bound sites.
    data=(directory/f"RESTARTS/restart{step}.dat").read_text()
    lines=data.split("#All Molecules and coordinates")[1].split("#All Complexes")[0].splitlines()[2:]
    points=[]
    for i,row in enumerate(lines):
        flags=row.split()
        if len(flags)!=6 or flags[1:]!=["0","0","0","1","0"]:
            continue
        if float(flags[0])!=0.0001:
            continue
        kind=int(lines[i-1].split()[3])
        xyz=list(map(float,lines[i+1].split()))
        assert xyz[1:]==[0.,0.]
        points.append((kind,xyz[0],lines[i+2].split()[0]=="1"))
    assert len(points)==n
    for j,(k,x,free) in enumerate(points):
        for kind,y,available in points[:j]:
            if free and available and k!=kind:
                assert abs(x-y)>=2.*(1.-1e-10),(directory,step,x,y)


def compare(case,model,seed):
    d=root/f"{case}-{model}-{seed}"
    d.mkdir()
    a,b=cases[case]
    for file in ["A.mol","R.mol"]:
        shutil.copy(fixture/file,d)
    text = (fixture/(model+".inp")).read_text()
    text = text.replace("A : 1",f"A : {len(a)}").replace("R : 1",f"R : {len(b)}")
    (d/"model.inp").write_text(text)
    (d/"coords").write_text(positions((a,b)))
    end=64 if model=="release" else 20
    args=["-f","model.inp","-s",str(seed),"-c","coords"]
    for label,cmd in (("cpp",[cpp,*args]),("rust",[rust,*args,"--serial-neighbors","--out","rs"])):
        with (d/(label+".log")).open("w") as f:
            try:
                result=subprocess.run(cmd,cwd=d,stdout=f,stderr=f,timeout=30)
            except subprocess.TimeoutExpired:
                return [end,label+"-timeout","-","-","-","-"]
            if result.returncode:
                return [end,label+"-failed","-","-","-","-"]
    ref,got=d/"DATA",d/"rs"
    n=len(a)+len(b)
    x,y=(frames(folder/"trajectory.xyz",n) for folder in (ref,got))
    p,q=(copies(folder/"copy_numbers_time.dat") for folder in (ref,got))
    assert set(x)==set(y)==set(range(end+1))
    for step in range(1,end+1):
        validate_positions(d,step,n)
    first=lambda bad:next((i for i in range(1,end+1) if bad(i)),0)
    different=first(lambda i:x[i]!=y[i])
    count=first(lambda i:p[i]!=q[i])
    rng=first(lambda i:(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
               (got/f"RESTARTS/rng_state{i}").read_bytes()[:4996])
    return [end,"different" if any((different,count,rng)) else "same",different,count,rng,max(p)]


with (root/"many.tsv").open("w") as file:
    writer=csv.writer(file,delimiter="\t",lineterminator="\n")
    writer.writerow("case model seed steps outcome xyz count rng peak".split())
    failures=[]\n    for name in cases:
        for model in ("model","988.19","release"):
            for seed in (1,17,123,832):
                row=[name,model,seed,*compare(name,model,seed)]
                writer.writerow(row)
                file.flush()
                print(*row)
                if row[4]!="same":
                    failures.append(row)
    assert not failures,failures
