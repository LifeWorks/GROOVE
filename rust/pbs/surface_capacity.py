"""Competition for the last available surface site with no forced events."""
from concurrent.futures import ThreadPoolExecutor
import csv
from hashlib import sha256
from itertools import product
from math import cos, sin, pi
import os
import shutil
from subprocess import TimeoutExpired
import traceback

from site_switch import root, cpp, rust
from surface_sequence import run
from surface_cycles import inputs, stream, balance, delta, events
from surface_exchange import frames

single = os.getenv("CAPACITY_SINGLE")=="1"
search = [] if single else ["--serial-neighbors"]


def history(d,sites,begin=0,foreign=False):
    if not single:
        return stream(d,sites,4,begin,10,foreign)
    out = d/"DATA" if foreign else d
    with (out/"copy_numbers_time.dat").open() as f:
        header,*rows = csv.reader(f)
    counts = {}
    for time,*fields in rows:
        i = round(float(time)*1e7)
        free,a,m,ma = map(int,fields)
        assert free+ma==sites and m+ma==a==16 and 0<=free<=sites
        assert counts.setdefault(i,[free,a,m,ma])==[free,a,m,ma]
    assert list(counts)==list(range(begin,11))
    poses = frames(out)
    assert sorted(poses)==list(range(begin+int(foreign and begin>0),11))
    mt = {i:(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(begin+1,11)}
    assert all(len(v)==4996 for v in mt.values())
    return header,counts,poses,mt


def single_balance(d,data):
    active,seen = set(),set()
    changes = events(d)
    binds = releases = 0
    for i,values in data[1].items():
        for tag,action,k,idx,site,m,j,ms in changes:
            if tag!=f"ITR:{i}":
                continue
            assert (k,site,m,j,ms)==("A","1","M","0","0")
            assert 1<=int(idx)<=16
            if action=="BOND":
                assert idx not in active
                active.add(idx)
                seen.add(idx)
                binds += 1
            else:
                assert action=="BREAK"
                active.remove(idx)
                releases += 1
        assert len(active)==values[-1]
    assert binds+releases==len(changes)
    return binds,releases,binds-len(seen)


def setup(d,shape,sites,policy):
    count = inputs(d,shape,4,policy)
    model = d/"model.inp"
    text = model.read_text().replace(f"M : {count}",f"M : {sites}")
    if shape=="box":
        text = text.replace("[470,470,752]","[12,12,24]")
        assert "[12,12,24]" in text
    else:
        text = text.replace("sphereR = 70","sphereR = 5")
        assert "sphereR = 5" in text
    if os.getenv("CAPACITY_GRID")=="turnover":
        text = text.replace("offRatekb = 1e12","offRatekb = 1e15")
        text = text.replace("offRatekb = 1e11","offRatekb = 1e14")
        text = text.replace("offRatekb = 5e10","offRatekb = 5e13")
    if single:
        header = text.split("    A : 4")[0]
        rule = text.split("start reactions")[1].split("### A+B")[0]
        assert rule.count("<->")==1
        text = header+"    A : 16\nend molecules\nstart reactions"+rule.rstrip()+"\nend reactions\n"
    model.write_text(text)
    carrier = d/"M.mol"
    mol = carrier.read_text()
    assert mol.count("[0.5,0.5,0]")==1
    carrier.write_text(mol.replace("[0.5,0.5,0]","[0.025,0.025,0]"))
    # Separate the competing types. Rods of the same type have no pair rule.
    coords = []
    for k,label in enumerate("ABCD"):
        path = d/(label+".mol")
        mol = path.read_text()
        assert mol.count("[50.0,50.0,50.0]")==1
        path.write_text(mol.replace("[50.0,50.0,50.0]","[0.25,0.25,0.25]"))
        for i in range(4):
            index = 1+i+4*k
            a = k*pi/2
            side = .58*(1 if i%2 else -1)
            if shape=="box":
                r,z = (4.15+.58*(1 if i//2 else -1),-10.910)
            else:
                z = .58*(1 if i//2 else -1)
                r = (3.9**2-z*z-side*side)**.5
            x,y = r*cos(a)-side*sin(a),r*sin(a)+side*cos(a)
            kind = "A" if single else label
            coords.append(f"ATOM  {index:5d} COM    {kind} {index:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    (d/"start.txt").write_text("".join(coords))


def exchange(d,args,sites,expected,stock,free):
    # Save the first maximally occupied frame with work left to do.
    # If a site subsequently reopens, also save the first such frame.
    at = min(range(1,10),key=free.__getitem__)
    steps = [at]
    for t in range(at+1,10):
        if free[t]>free[at]:
            steps.append(t)
            break
    full = d/"full"
    def solve(label,source,end):
        run(d,label,[rust,"-f","model.inp",*search,*source,
                     "--until",str(end),"--export-cpp","--out",label])
        return d/label
    def contents(path):
        return (path/"restart.rsdat").read_bytes()
    def resumed(label,dat,mt,at):
        target = d/label
        target.mkdir()
        shutil.copy(dat,target/"restart.dat")
        shutil.copy(mt,target/"rng_state")
        run(target,"cpp",[cpp,"-r","restart.dat",*args[-2:]],timeout=120)
        return history(target,sites,at,True)
    with (d/"cuts.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("step free layout native own old returned self cross sha".split())
        for i in steps:
            saved = solve(f"cut{i}",args[2:],i)
            native = solve(f"native{i}",["-r",saved/"restart.rsdat"],10)
            assert contents(native)==contents(full)
            assert events(saved)+events(native)==events(full)
            before = d/f"RESTARTS/restart{i}.dat",d/f"RESTARTS/rng_state{i}"
            marked = saved/"restart.dat",saved/"rng_state"
            results = [delta(expected,history(native,sites,i))]
            for label,source in [("own",marked),("old",before)]:
                folder = solve(f"{label}{i}",["--import-cpp",source[0],"--cpp-rng",source[1]],10)
                assert events(folder)==events(native)
                results.append(delta(expected,history(folder,sites,i)))
            back = resumed(f"back{i}",*marked,i)
            direct = resumed(f"self{i}",*before,i)
            results.extend([delta(expected,back),delta(stock,direct),delta(direct,back)])
            assert all(r[0]==r[2]=="-" for r in results),results
            w.writerow([i,free[i],contents(saved).split()[1].decode(),*[r[1] for r in results],
                        sha256(contents(saved)).hexdigest()])
            assert all(r[1]=="-" for r in results),results


def check(key):
    shape,sites,policy,seed = key
    d = root/f"{shape}-{sites}-{policy}-{seed}"
    setup(d,shape,sites,policy)
    args = ["-f","model.inp","-c","start.txt","-s",str(seed)]
    full = d/"full"
    run(d,"rust",[rust,*args,*search,"--export-cpp","--out",full])
    data = history(full,sites)
    counts = single_balance(full,data) if single else balance(full,data,4)
    free = [row[0] for row in data[1].values()]
    assert all(0<=v<=sites for v in free)
    run(d,"cpp",[cpp,*args],timeout=120)
    original = history(d,sites,foreign=True)
    first = delta(data,original)
    if os.getenv("CAPACITY_EXCHANGE")=="1":
        assert first==["-"]*3
        exchange(d,args,sites,data,original,free)
    return [*counts,",".join(map(str,free)),",".join(str(r[0]) for r in original[1].values()),
            *first,sha256((full/"restart.rsdat").read_bytes()).hexdigest()]


def exercise(key):
    try:
        return check(key)
    except (RuntimeError,AssertionError,TimeoutExpired):
        traceback.print_exc()
        return ["failed"]*9


if __name__=="__main__":
    grid = list(product(("box","sphere"),(1,2,4),("rapid","mixed","held"),(123,61,17,23)))
    selection = os.getenv("CAPACITY_GRID","small")
    assert selection in ("small","placement","turnover")
    if selection=="placement":
        grid = list(product(("box","sphere"),(1,),("held",),range(1,65)))
    if os.getenv("CAPACITY_PILOT")=="1":
        grid = [k for k in grid if k[1]==1 and k[3]==123]
    with ThreadPoolExecutor(max_workers=2) as pool, (root/"surface_capacity.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("shape sites policy seed captures releases rebindings free original count xyz rng final".split())
        passed = 0
        for key,row in zip(grid,pool.map(exercise,grid)):
            w.writerow([*key,*row])
            out.flush()
            print(*key,*row[:-1])
            passed += row[5:8]==["-"]*3
        assert passed==len(grid),passed
