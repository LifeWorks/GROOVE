"""Locate the first axial divergence using printed coordinates, occupancy and GSL."""
import csv
from itertools import permutations
import os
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


mode=os.environ.get("MIXED","0")
assert mode in ("0", "1", "many", "compete", "parallel", "independent")
mixed=mode not in ("0", "parallel", "independent")
if mode=="compete":
    cases = {"".join(order):None for order in permutations("ARB")}
elif mode in ("parallel","independent"):
    cases={"y": [(0,0), (40,0)], "z": [(0,0), (0,40)],
           "diagonal": [(0,0), (12,12), (-12,-12)], "close": [(0,0), (16.697,0)]}
elif mode=="many":
    cases={f"{kind}-{label}":coords for kind in ("A","R") for label,coords in cases.items()}
elif mixed:
    cases={f"{type_}-{label}":(type_,xyz) for type_ in ("A","R") for label,xyz in [
        ("axis", (2.,0.,0.)), ("normal",(0.,0.,2.)), ("diagonal",(1.2,1.6,0.)),
        ("apart",(2.,2.,2.))]}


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
        header, *rows = csv.reader(f)
        if mode == "compete":
            assert len(header) == 6
            counts = [tuple(map(int, row[1:])) for row in rows]
            assert all(sum(r[-2:]) <= 1 and sum(r[:3])+2*sum(r[3:]) == 3 for r in counts)
            return counts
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
    if mode in ("parallel","independent"):
        lines = cases[case]
        for name in ("A.mol", "R.mol"):
            shutil.copy(fixture/name,d)
        text = (fixture/(model+".inp")).read_text()
        for kind in "AR":
            text = text.replace(f"{kind} : 1", f"{kind} : {len(lines)}")
        (d/"model.inp").write_text(text)
        source_rows = (fixture/"contact.txt").read_text().splitlines()
        (d/"coords").write_text("".join(f"{row[:38]}{y:8.3f}{z:8.3f}\n"
                                          for row in source_rows for y,z in lines))
        if mode=="independent":
            # C++ comparison tracks have disjoint capture zones. Project only
            # their fixed transverse positions, leaving the axial motion intact.
            nearby={"y":[(0,0),(.125,0)],"z":[(0,0),(0,.001)],
                    "diagonal":[(0,0),(.5,.5),(-.5,-.5)],"close":[(0,0),(16.696,0)]}[case]
            (d/"near").write_text("".join(f"{row[:38]}{y:8.3f}{z:8.3f}\n"
                                          for row in source_rows for y,z in nearby))
        n = 2 * len(lines)
    elif mode == "compete":
        source = fixture/"competition"
        for mol in source.glob("*.mol"):
            shutil.copy(mol,d)
        text = (source/"release.inp").read_text()
        text = text.replace("    A : 1\n    R : 1\n    B : 1", "\n".join(f"    {k} : 1" for k in case))
        if model != "release":
            text = text.replace("nItr = 65", "nItr = 21").replace("offRatekb = 10000000", "offRatekb = 0")
        if model == "model":
            text = text.replace("onRate3Dka = 988.19", "onRate3Dka = 1")
        (d/"model.inp").write_text(text)
        rows = {line[17:21].strip():line for line in (source/"contact.txt").read_text().splitlines()}
        (d/"coords").write_text("".join(rows[k]+"\n" for k in case))
        n = 3
    else:
        a,b=([0],[0]) if mode=="1" else cases[case]
        for file in ["A.mol","R.mol"]:
            shutil.copy(fixture/file,d)
        text = (fixture/(model+".inp")).read_text()
        text = text.replace("A : 1",f"A : {len(a)}").replace("R : 1",f"R : {len(b)}")
        (d/"model.inp").write_text(text)
        if mixed:
            kind=case[0]
            bulk="R" if kind=="A" else "A"
            mol=d/(bulk+".mol")
            mol.write_text(mol.read_text().replace("20.0,0.0,0.0","20.0,20.0,20.0").replace("isPromoter = true","isPromoter = false"))
        if mode=="1":
            _,xyz=cases[case]
            coords=[]
            for line in (fixture/"contact.txt").read_text().splitlines():
                p=xyz if line[17:21].strip()==bulk else (0.,0.,0.)
                coords.append(line[:30]+"".join(f"{v:8.3f}" for v in p))
            (d/"coords").write_text("\n".join(coords)+"\n")
        else:
            (d/"coords").write_text(positions((a,b)))
        n=len(a)+len(b)
    end=64 if model=="release" else 20
    args=["-f","model.inp","-s",str(seed),"-c","coords"]
    rust_args=[*args,"--serial-neighbors"]
    if mode=="independent":
        rust_args[5]="near"
        rust_args.append("--independent-fibers")
    for label,cmd in (("cpp",[cpp,*args]),("rust",[rust,*rust_args,"--out","rs"])):
        with (d/(label+".log")).open("w") as f:
            try:
                result=subprocess.run(cmd,cwd=d,stdout=f,stderr=f,timeout=120)
            except subprocess.TimeoutExpired:
                return [end,label+"-timeout","-","-","-","-"]
            if result.returncode:
                return [end,label+"-failed","-","-","-","-"]
    ref,got=d/"DATA",d/"rs"
    x,y=(frames(folder/"trajectory.xyz",n) for folder in (ref,got))
    p,q=(copies(folder/"copy_numbers_time.dat") for folder in (ref,got))
    assert set(x)==set(y)==set(range(end+1))
    if mode in ("parallel","independent"):
        for step in range(1,end+1):
            assert [r[1:] for r in y[step]] == [r[1:] for r in y[0]]
        if mode=="independent":
            assert [p[1:] for p in y[0][::2]]==nearby*2
            for step,frame in x.items():
                assert [p[1:] for p in frame[::2]]==lines*2
                x[step]=[(p[0],*nearby[(i//2)%len(nearby)]) for i,p in enumerate(frame)]
            for name,cmd in [("prefix",[*rust_args,"--until","3"]),
                             ("resume",["-f","model.inp","--serial-neighbors","--independent-fibers",
                                        "-r","prefix/restart.rsdat"])]:
                with (d/(name+".log")).open("w") as log:
                    subprocess.run([rust,*cmd,"--out",name],cwd=d,stdout=log,stderr=log,check=True,timeout=45)
            assert (d/"resume/restart.rsdat").read_bytes()==(got/"restart.rsdat").read_bytes()
    elif not mixed:
        for step in range(1,end+1):
            validate_positions(d,step,n)
    first=lambda bad:next((i for i in range(1,end+1) if bad(i)),0)
    different=first(lambda i:x[i]!=y[i])
    count=first(lambda i:p[i]!=q[i])
    rng=first(lambda i:(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
               (got/f"RESTARTS/rng_state{i}").read_bytes()[:4996])
    peak = max(p)
    if mode == "compete":
        seen = {r[-2:] for r in q}
        peak = int((1,0) in seen)+2*int((0,1) in seen)
    return [end,"different" if any((different,count,rng)) else "same",different,count,rng,peak]


with (root/"many.tsv").open("w") as file:
    writer=csv.writer(file,delimiter="\t",lineterminator="\n")
    writer.writerow("case model seed steps outcome xyz count rng peak".split())
    failures=[]
    for name in cases:
        for model in ("model","988.19","release"):
            for seed in (1,17,123,832):
                row=[name,model,seed,*compare(name,model,seed)]
                writer.writerow(row)
                file.flush()
                print(*row)
                if row[4]!="same":
                    failures.append(row)
    assert not failures,failures
