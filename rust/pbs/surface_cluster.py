"""Natural surface cluster retries with a center and surrounding unlinked rods."""
import csv
from itertools import product
import shutil
from math import cos, pi, sin
import os
from pathlib import Path
from subprocess import TimeoutExpired
import sys
import traceback

from site_switch import cpp, root, rust
from surface_sequence import run
from surface_exchange import frames
from surface_contacts import prepare


def instrument():
    p = Path("rust/src/assembly/cluster.rs")
    text = p.read_text()
    for needle,line in [
        ("        let dt = sim.model.dt / steps as f64;",
         'eprintln!("sweep {} {} {} {}",sim.iteration,self.contact_count(sim),steps,0);'),
        ("                attempts += 1;\n                if attempts == 100 {",
         'eprintln!("sweep {} {} {} {}",sim.iteration,self.contact_count(sim),steps,attempts);')
    ]:
        assert text.count(needle)==1
        first,*rest = needle.splitlines()
        text = text.replace(needle,"\n".join([first,line,*rest]))
    p.write_text(text)


def ring(d,region,n,r,capacity):
    prepare(d,"sphere",r)
    if os.getenv("RING_SET")=="threshold":
        # D=3 gives the two anchored rods a 6.42 nm neighbor cutoff.
        # A 3.4 nm initial ring keeps all A-B separations above sigma
        # through independent captures on opposite sides of their tips.
        m = d/"M.mol"
        text = m.read_text()
        assert text.count("[0.5,0.5,0]")==1
        m.write_text(text.replace("[0.5,0.5,0]","[3.0,3.0,0]"))
    path = d/"model.inp"
    txt = path.read_text().replace("start parameters","start parameters\n    clusterOverlapCheck = true")
    txt = txt.replace("B : 1",f"B : {n}").replace("M : 3300",f"M : {capacity}")
    txt = txt.replace("onRate3DMacro = 0.05","onRate3Dka = 0").replace("offRateMacro = 1 #","offRatekb = 0 #")
    path.write_text(txt)
    if region=="equator":
        center = (41.340,55.120,0.300)
        u,v = (0.,0.,1.),(-0.8,0.6,0.)
    else:
        center = (0.1,-0.2,-68.96)
        u,v = (1.,0.,0.),(0.,1.,0.)
    coords = [center]
    for j in range(n):
        t = j*2*pi/n
        coords.append(tuple(x+r*(a*cos(t)+b*sin(t)) for x,a,b in zip(center,u,v)))
    (d/"start.txt").write_text("".join(f"ATOM  {i:5d} COM    {'A' if i==1 else 'B'} {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                                      for i,(x,y,z) in enumerate(coords,1)))


def series(out,n,capacity):
    with (out/"copy_numbers_time.dat").open() as f:
        header,*rows = csv.reader(f)
    data = {}
    for t,*fields in rows:
        step = round(float(t)*1e7)
        m,a,x,b,y,ma,ab,mb = map(int,fields)
        assert m+ma+mb==capacity and a==x+ma==1 and b==mb+y==n and ab==0
        assert step not in data or fields==data[step]
        data[step]=fields
    return header,data


def stats(d,mode,n,capacity):
    text = (d/(mode+".log")).read_text()
    sweeps = [list(map(int,row.split()[1:])) for row in text.splitlines() if row.startswith("sweep ")]
    peaks = [max((s[i] for s in sweeps),default=0) for i in (1,2,3)]
    exhaustion = sum(s[3]==100 for s in sweeps)
    _,data = series(d/mode,n,capacity)
    bound = max(int(row[-1])+int(row[-3]) for row in data.values())
    return [bound,*peaks,exhaustion]


def compare(target,other,n,capacity,at,foreign):
    out = other/"DATA" if foreign else other
    h,ref = series(target,n,capacity)
    labels,actual = series(out,n,capacity)
    assert h==labels and sorted(actual)==list(range(at,11))
    xyz,poses = frames(target),frames(out)
    assert sorted(poses)==list(range(at+int(at>0 and foreign),11))
    first = lambda pred:next((i for i in range(at,11) if pred(i)),"-")
    def changed(i):
        f = f"RESTARTS/rng_state{i}"
        return i>at and (target/f).read_bytes()[:4996]!=(other/f).read_bytes()[:4996]
    return [first(lambda i:actual[i]!=ref[i]),first(lambda i:i in poses and poses[i]!=xyz[i]),first(changed)]


def selected():
    # Independent first captures, partial captures and five-substep cases.
    for n,seed,radii in [
        (8,99,[1.8,2.,2.2,2.4]),(12,123,[1.8,2.,2.2,2.4]),
        (15,61,[1.8,2.,2.2,2.4]),(15,123,[2.,2.2,2.4]),
        (15,1,[2.2,2.4]),(16,1,[2.4]),(20,61,[2.4]),
        (15,23,[1.35,1.8,2.,2.2]),(16,61,[1.35]),(20,99,[2.4]),
        (31,23,[1.35,1.8,2.,2.2,2.4]),(31,99,[2.4])
    ]:
        for r in radii:
            yield "equator",n,r,seed,3800


def splits(d,mode,base,policy,args,n,capacity):
    def solve(name,state):
        run(d,name,[rust,*base,*policy,*state,"--out",name,"--export-cpp"])
        return d/name
    for at in (1,3):
        prefix = f"{mode}-{at}"
        first = solve(prefix+"-cut",[*args,"--until",str(at)])
        native = solve(prefix+"-native",["-r",first/"restart.rsdat"])
        assert (native/"restart.rsdat").read_bytes()==(d/mode/"restart.rsdat").read_bytes()
        assert compare(d/mode,native,n,capacity,at,False)==["-"]*3
        imported = solve(prefix+"-import",["--import-cpp",first/"restart.dat","--cpp-rng",first/"rng_state"])
        assert compare(d/mode,imported,n,capacity,at,False)==["-"]*3


def check(region,n,r,seed,capacity):
    d = root/f"{region}-{n}-{r}-{seed}-{capacity}"
    ring(d,region,n,r,capacity)
    base = ["-f","model.inp"]
    args = ["-c","start.txt","-s",str(seed)]
    result = []
    for mode in ("serial","physical"):
        policy = ["--serial-neighbors"] if mode=="serial" else []
        run(d,mode,[rust,*base,*policy,*args,"--out",mode,"--export-cpp"])
        result += stats(d,mode,n,capacity)
        if os.getenv("RING_SPLITS")=="1":
            splits(d,mode,base,policy,args,n,capacity)
    if os.getenv("PILOT_ONLY")=="1":
        return [*result,*["-"]*4]
    run(d,"cpp",[cpp,*base,*args],timeout=60)
    falls = (d/"cpp.log").read_text(errors="replace").count("Now try pairs")
    comparison = compare(d/"serial",d,n,capacity,0,True)
    if os.getenv("RING_SPLITS")=="1" and 1 not in comparison[::2]:
        run(d,"original",[rust,*base,"--serial-neighbors","--out","original","--export-cpp",
                          "--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1"])
        imported = compare(d/"serial",d/"original",n,capacity,1,False)
        back = d/"back"
        back.mkdir()
        for name in ("restart.dat","rng_state"):
            shutil.copy(d/"serial-1-cut"/name,back)
        run(back,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
        returned = compare(d/"serial",back,n,capacity,1,True)
        with (d/"exchange.tsv").open("w") as f:
            w = csv.writer(f,delimiter="\t",lineterminator="\n")
            w.writerow(["direction","count","xyz","rng"])
            w.writerow(["import",*imported])
            w.writerow(["return",*returned])
        assert imported[::2]==["-","-"] and returned[::2]==comparison[::2]
    return [*result,falls,*comparison]


def main():
    grid = product(("equator","pole"),(1,8,15,16,31),(1.35,1.8),(123,),(3800,))
    if os.getenv("RING_SET")=="threshold":
        grid = product(("equator","pole"),(29,30,31,32),(3.4,),(123,61,23),(3800,))
    if os.getenv("RING_SET")=="all":
        grid = list(grid)+list(selected())
    if os.getenv("RING_SET")=="selected":
        grid = selected()
    if os.getenv("RING_PILOT")=="1":
        assert os.getenv("PILOT_ONLY")=="1"
        grid = product(("equator",),(1,8,12,15,16,20,31),
                       (1.35,1.8,2.,2.2,2.4),(123,1,17,61,99,23),(3800,))
    grid = list(grid)
    with (root/"surface_cluster.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("region n r seed sites serial visits steps attempts falls physical pairs divisions retries fallback cpp count xyz rng".split())
        matched = 0
        for params in grid:
            try:
                row = check(*params)
            except (AssertionError,RuntimeError,TimeoutExpired):
                traceback.print_exc()
                row = ["failed"]*14
            w.writerow([*params,*row])
            out.flush()
            print(*params,*row)
            matched += row[-3:]==["-"]*3
        assert matched==len(grid),matched


if __name__=="__main__":
    if sys.argv[1:]==["instrument"]:
        instrument()
    else:
        main()
