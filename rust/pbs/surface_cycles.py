"""Repeated capture and release of four rod types on a shared implicit surface."""
import csv
from hashlib import sha256
from itertools import product
from math import cos, pi, sin
import os
import shutil
from subprocess import TimeoutExpired
import traceback

from site_switch import cpp, root, rust
from surface_sequence import prepare, run, counts, kinds
from surface_exchange import frames


profiles = {"rapid":["1e12"]*4, "mixed":["1e11","1e12","5e10","0"],
            "held":["0","1e12","0","1e12"]}


def inputs(d,shape,copies,profile):
    capacity = prepare(d,shape,"held",copies)
    model = (d/"combined.inp").read_text().replace("start parameters",
            "start parameters\n    assocDissocWrite = true")
    lines = []
    for line in model.splitlines():
        if "<->" in line:
            active = "M(m)" in line
            code = kinds.index(line.strip()[0])
        if line.strip().startswith("onRate"):
            line = "    onRate3Dka = "+("1e7" if active else "0")
        if line.strip().startswith("offRate"):
            line = "    offRatekb = "+(profiles[profile][code] if active else "0")
        lines.append(line)
    (d/"model.inp").write_text("\n".join(lines)+"\n")
    coords = []
    for i in range(4*copies):
        t = 2*pi*(i+0.37)/(4*copies)
        r,z = (100.,-374.910) if shape=="box" else (68.9,0.3)
        x,y = r*cos(t),r*sin(t)
        coords.append(f"ATOM  {i+1:5d} COM    {kinds[i//copies]} {i+1:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    (d/"start.txt").write_text("".join(coords))
    return capacity


def stream(d,capacity,copies,begin,end,foreign=False):
    out = d/"DATA" if foreign else d
    h,rows = counts(out,capacity,copies)
    if foreign and len(rows)==end-begin+2:
        assert rows[-1]==rows[-2]
        rows.pop()
    assert len(rows)==end-begin+1
    assert not any(row[j] for row in rows for j in [10,12,14,15])
    xyz = frames(out)
    assert sorted(xyz)==list(range(begin+int(foreign and begin>0),end+1))
    mt = {i:(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(begin+1,end+1)}
    assert all(len(v)==4996 for v in mt.values())
    return h,dict(enumerate(rows,begin)),xyz,mt


def delta(expected,actual):
    assert expected[0]==actual[0]
    return [next((str(i) for i,v in b.items() if v!=a[i]),"-") for a,b in zip(expected[1:],actual[1:])]


def events(d):
    with (d/"assoc_dissoc_time.dat").open() as f:
        return list(csv.reader(f))


def balance(folder,data,copies):
    active = set()
    seen = set()
    binds = releases = repeats = 0
    changes = events(folder)
    for i,values in data[1].items():
        for tag,action,k,idx,site,m,j,ms in changes:
            if tag!=f"ITR:{i}":
                continue
            assert (site,m,j,ms)==("1","M","0","0")
            index = int(idx)
            assert 1<=index<=4*copies and k==kinds[(index-1)//copies]
            if action=="BOND":
                assert index not in active
                active.add(index)
                repeats += index in seen
                seen.add(index)
                binds += 1
            else:
                assert action=="BREAK" and index in active
                active.remove(index)
                releases += 1
        assert [values[j] for j in (9,11,13,16)]==[
            sum((p-1)//copies==k for p in active) for k in range(4)]
    assert len(changes)==binds+releases
    return [binds,releases,repeats]


def check(shape,copies,profile,seed):
    d = root/f"{shape}-{copies}-{profile}-{seed}"
    capacity = inputs(d,shape,copies,profile)
    start = ["-c","start.txt","-s",str(seed)]
    base = ["-f","model.inp"]
    run(d,"cpp",[cpp,*base,*start])
    def solve(name,args,end=10):
        run(d,name,[rust,*base,"--serial-neighbors",*args,"--until",str(end),"--out",name,"--export-cpp"])
        return d/name
    full = solve("full",start)
    expected = stream(full,capacity,copies,0,10)
    stock = stream(d,capacity,copies,0,10,True)
    first = delta(expected,stock)
    stats = balance(full,expected,copies)
    details = []
    controls = []
    baseline = os.getenv("CYCLE_SOURCE")
    if baseline:
        previous = root.parent/baseline
        assert (previous/"job.log").read_text().splitlines()[0]=="Testing 2bed265a820952981144312d6c0f4ec3ce87f330"
        previous = previous/d.name
        for name in ("model.inp","start.txt",*[k+".mol" for k in kinds+"M"]):
            assert (previous/name).read_bytes()==(d/name).read_bytes()
        reference = stream(previous/"full",capacity,copies,0,10)

    for at in (1,4,7):
        prefix = f"step{at}"
        cut = solve(prefix,start,at)
        result = solve(prefix+"-native",["-r",cut/"restart.rsdat"])
        assert (full/"restart.rsdat").read_bytes()==(result/"restart.rsdat").read_bytes()
        assert events(cut)+events(result)==events(full)
        assert delta(expected,stream(result,capacity,copies,at,10))==["-"]*3
        own = solve(prefix+"-own",["--import-cpp",cut/"restart.dat","--cpp-rng",cut/"rng_state"])
        self_read = delta(expected,stream(own,capacity,copies,at,10))
        assert self_read[::2]==["-","-"]
        assert events(own)==events(result)
        if os.getenv("CYCLE_PILOT")=="1":
            continue
        old = solve(prefix+"-old",["--import-cpp",d/f"RESTARTS/restart{at}.dat",
                                     "--cpp-rng",d/f"RESTARTS/rng_state{at}"])
        incoming = delta(stock,stream(old,capacity,copies,at,10))
        back = d/(prefix+"-back")
        back.mkdir()
        for name in ("restart.dat","rng_state"):
            shutil.copy(cut/name,back)
        run(back,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
        outgoing = delta(expected,stream(back,capacity,copies,at,10,True))
        details.append((at,self_read[1],*incoming,*outgoing))
        if baseline:
            v10 = solve(prefix+"-v10",["-r",previous/prefix/"restart.rsdat"])
            saved = (previous/"full/restart.rsdat").read_bytes()
            assert saved.startswith(b"NERDSS-RS 10 ") and (v10/"restart.rsdat").read_bytes()==saved
            assert delta(reference,stream(v10,capacity,copies,at,10))==["-"]*3
            assert events(previous/prefix)+events(v10)==events(previous/"full")
            control = d/(prefix+"-control")
            control.mkdir()
            shutil.copy(d/f"RESTARTS/restart{at}.dat",control/"restart.dat")
            shutil.copy(d/f"RESTARTS/rng_state{at}",control/"rng_state")
            run(control,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
            rerun = stream(control,capacity,copies,at,10,True)
            change = delta(stock,rerun)
            assert change[::2]==["-","-"]
            against = delta(rerun,stream(back,capacity,copies,at,10,True))
            controls.append([at,sha256(saved).hexdigest(),change[1],*against])
    if baseline:
        with (d/"control.tsv").open("w") as f:
            w = csv.writer(f,delimiter="\t",lineterminator="\n")
            w.writerow("step v10 cpp_self count xyz rng".split())
            w.writerows(controls)
    with (d/"exchange.tsv").open("w") as f:
        w = csv.writer(f,delimiter="\t",lineterminator="\n")
        w.writerow("step own_xyz incoming xyz rng outgoing returned mt".split())
        w.writerows(details)
    exact = sum(row[1:]==tuple(["-"]*7) for row in details)
    return [*stats,*first,len(details),exact,sha256((full/"restart.rsdat").read_bytes()).hexdigest()]


def main():
    grid = list(product(("box","sphere"),(1,4),profiles,(123,61,17,23)))
    with (root/"surface_cycles.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("shape copies profile seed captures releases rebindings count xyz rng cuts exact final".split())
        matched = 0
        for params in grid:
            try:
                row = check(*params)
            except (AssertionError,RuntimeError,TimeoutExpired):
                traceback.print_exc()
                row = ["failed"]*9
            w.writerow([*params,*row])
            out.flush()
            print(*params,*row[:-1])
            matched += row[3:6]==["-"]*3 and row[6]==row[7]
        assert matched==len(grid),matched


if __name__=="__main__":
    main()
