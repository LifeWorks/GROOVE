"""Compare reversible capture of a soluble point on two separate axial tracks."""
import csv
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root, exchange

fixture=Path("rust/tests/fixtures/fiber/competition")


def run(axis, rate, gap, seed, start_at):
    d=root/f"{axis}-{rate}-{gap}-{seed}-{start_at}"
    d.mkdir()
    for t in fixture.glob("*.mol"):
        shutil.copy(t,d)
    text=(fixture/"transfer.inp").read_text().replace("offRatekb = 10000000",f"offRatekb = {rate}")
    (d/"model.inp").write_text(text)
    points=(fixture/"transfer.txt").read_text().splitlines()
    origin={"middle":0,"A":2-gap/2,"R":gap/2-2}[start_at]
    points=[line[:38]+f"{v:8.3f}"+line[46:] for line,v in zip(points,(-gap/2,gap/2,origin))]
    if axis=="z":
        points=[line[:38]+line[46:54]+line[38:46] for line in points]
    (d/"coords").write_text("\n".join(points)+"\n")
    start=["-c","coords"]
    opts=["--serial-neighbors"]
    args=["-f","model.inp","-s",str(seed),*start]
    for name,command in (("cpp",[cpp,*args]),("rust",[rust,*args,*opts,"--out","rs"])):
        with (d/f"{name}.log").open("w") as out:
            subprocess.run(command,cwd=d,stdout=out,stderr=out,check=True,timeout=45)
    def read(name):
        with (d/name/"copy_numbers_time.dat").open() as f:
            header,*rows=csv.reader(f)
        assert len(rows) in (11,12)
        assert len(header)==6 and header[4].startswith("R(")
        bonds=[]
        for r in rows[:11]:
            a,b,c,bc,ac=map(int,r[1:])
            assert a+ac==b+bc==c+bc+ac==1
            bonds.append("A" if ac else "R" if bc else ".")
        lines=(d/name/"trajectory.xyz").read_text().splitlines()
        frames=[[tuple(map(float,line.split()[1:])) for line in lines[i+2:i+8:2]]
                for i in range(0,88,8)]
        return "".join(bonds),frames
    old,x=read("DATA")
    new,y=read("rs")
    for i,(a,r,b) in enumerate(y):
        assert a[1:]==y[0][0][1:] and r[1:]==y[0][1][1:]
        if i and new[i]!=".":
            p=a if new[i]=="A" else r
            assert abs(sum((u-v)**2 for u,v in zip(p,b))-4)<1e-5
            if new[i]==new[i-1]:
                assert b[1:]==y[i-1][2][1:]
    first=lambda same:next((i for i in range(1,11) if not same(i)),"-")
    xyz=first(lambda i:x[i]==y[i])
    rng=first(lambda i:(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]==
              (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996])
    changes=[]
    prev=None
    for i,c in enumerate(new):
        if c!=".":
            if prev is not None and c!=new[prev]:
                assert i>prev+1
                changes.append(abs(y[i][2]["xyz".index(axis)]-y[prev][2]["xyz".index(axis)]))
            prev=i
    if changes:
        assert min(changes)>=gap-4-1e-6
    return [old,new,xyz,rng,*exchange(d,seed,start,opts),len(changes),max(changes,default=0)]


with (root/"transfer.tsv").open("w") as f:
    w=csv.writer(f,delimiter="\t",lineterminator="\n")
    w.writerow("axis rate gap seed start cpp rust xyz rng native from_cpp to_cpp switches shift".split())
    for item in product("yz",("1e7","1e9"),(4,4.5,6),(1,2,7,17,123,832)):
        for start_at in (("middle",) if item[2]==4 else ("middle","A","R")):
            row=run(*item,start_at)
            print(*item,start_at,*row)
            w.writerow([*item,start_at,*row])
            f.flush()

subprocess.run(["python3", "-B", "rust/reports/9bz/check.py", root/"transfer.tsv"], check=True)
