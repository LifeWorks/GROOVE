"""Competition for the last available surface site with no forced events."""
from concurrent.futures import ThreadPoolExecutor
import csv
from hashlib import sha256
from itertools import product
from math import cos, sin, pi
import os
from subprocess import TimeoutExpired
import traceback

from site_switch import root, cpp, rust
from surface_sequence import run
from surface_cycles import inputs, stream, balance, delta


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
            coords.append(f"ATOM  {index:5d} COM    {label} {index:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    (d/"start.txt").write_text("".join(coords))


def check(key):
    shape,sites,policy,seed = key
    d = root/f"{shape}-{sites}-{policy}-{seed}"
    setup(d,shape,sites,policy)
    args = ["-f","model.inp","-c","start.txt","-s",str(seed)]
    full = d/"full"
    run(d,"rust",[rust,*args,"--serial-neighbors","--export-cpp","--out",full])
    data = stream(full,sites,4,0,10)
    counts = balance(full,data,4)
    free = [row[0] for row in data[1].values()]
    assert all(0<=v<=sites for v in free)
    run(d,"cpp",[cpp,*args],timeout=120)
    original = stream(d,sites,4,0,10,True)
    first = delta(data,original)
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
