"""Track surviving contacts whose auxiliary occupancy changed in a competing join."""
import csv
import math
import os
from itertools import product
from pathlib import Path
import re
import subprocess
from site_switch import cpp, rust, root, exchange

source = Path("rust/tests/fixtures/trimers/conditional-join.inp")
templates = Path("sample_inputs/VALIDATE_SUITE/trimer")
extra = ["x 0.15 0.1 0.05", "y -0.1 0.2 -0.2", "z 0.3 0.3 0.3", "w 0.05 0.2 0.15", "v -0.4 -0.1 0.2"]
widths = {"two":(2,2,2), "three":(3,2,2), "mixed":(2,4,7), "all":(7,7,7), "state":(4,4,4)}


def prepare(d, boundary, case, rate):
    model = source.read_text().replace("start parameters","start parameters\n    RNGwrite = 1")
    if rate:
        header,body = model.split("#Same sites - Dimer reactions")
        rules = body.split("#Trimer reactions")[0]
        pairs = [("A","a1","B","b2"), ("A","a2","C","c1"), ("C","c2","B","b1")]
        formulas = iter([f"{a}({x}) + {b}({y}) <-> {a}({x}!1).{b}({y}!1)" for a,x,b,y in pairs])
        rules = re.sub(r"(?m)^    .*<->.*$", lambda _: "    "+next(formulas),rules)
        model = header + rules.replace("onRate3Dka = 1\n",f"onRate3Dka = {rate}\n",1) + "end reactions\n"
    if boundary == "sphere":
        model = model.replace("WaterBox = [118.41,118.41,118.41]", "isSphere = true\n    sphereR = 100")
    for kind, n in zip("ABC",widths[case]):
        name = kind+".mol"
        mol = (templates/name).read_text()
        if n>2:
            mol = mol.replace("# bonds", "\n".join(extra[:n-2])+"\n# bonds")
        if case == "state":
            mol += "\nstate = x~U~P\nstate = y~U~P\n"
            model = model.replace(kind+" : 1",kind+" : 1(x~P,y~U)")
            if not rate:
                model = re.sub(r"("+kind+r"\([^)]*)\)",r"\1,x~P,y~U)",model)
        (d/name).write_text(mol)
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    (d/"model.inp").write_text(model)


def samples(path, width):
    with (path/"copy_numbers_time.dat").open() as f:
        names, *data = csv.reader(f)
    assert len(data) in (11,12)
    edges = [tuple(map(int,row[-3:])) for row in data[:11]]
    assert all(set(v) <= {0,1} for v in edges)
    poses = (path/"trajectory.xyz").read_text().splitlines()
    assert len(poses) in (width*11,width*12)
    return names, [v[1:] for v in data[:11]], [poses[i+2:i+width] for i in range(0,11*width,width)], "".join(str(sum(v)) for v in edges)


def contact(file,n):
    # Compare the still-free A(a2) with C(c1). A(a1) has just joined B.
    lines = file.read_text().split("#All Molecules and coordinates")[1].splitlines()
    start = 9 + 2*n + int(lines[6].split()[0])
    partners, own, other, w, survival, distance = [row.split()[1:] for row in lines[start:start+6]]
    for i, sites in enumerate(zip(partners,own,other)):
        if sites == ("2","1","0"):
            return tuple(float(values[i]) for values in (w,survival,distance))
    return None


def run(boundary, case, seed, rate=None):
    d = root/f"{boundary}-{case}-{seed}{'-'+rate if rate else ''}"
    d.mkdir()
    prepare(d,boundary,case,rate)
    args = ["-f","model.inp","-s",str(seed),"-c","coords"]
    opts = ["--serial-neighbors"]
    ref = cpp if boundary=="box" else root/"sphere"
    for name, cmd in [("cpp",[ref,*args]),("rust",[rust,*args,*opts,"--out","rs"])]:
        with (d/(name+".log")).open("w") as log:
            if subprocess.run(cmd,cwd=d,stdout=log,stderr=log,timeout=45).returncode:
                return [name+"-failed", *["-"]*(11 if rate else 9)]
    width = 5+sum(widths[case])
    a, counts, poses, left = samples(d/"DATA",width)
    b, values, coords, right = samples(d/"rs",width)
    def diff(x,y):
        return next((i for i,(u,v) in enumerate(zip(x,y)) if u!=v),"-")
    rng = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
                (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    tests = [int(a==b),diff(counts,values),diff(poses,coords),rng,
             *exchange(d,seed,("-c","coords"),opts,ref,step=1)]
    ok = tests==[1,"-","-","-",1,1,1]
    extra_fields = []
    if rate:
        status = "skip"
        if counts[1][-3:]==["1","0","0"] and values[1][-3:]==counts[1][-3:]:
            c = contact(d/"RESTARTS/restart1.dat",widths[case][0])
            r = contact(d/"split/restart.dat",widths[case][0])
            if c and c[1]>0:
                status = "match" if r and all(math.isclose(x,y,rel_tol=1e-9,abs_tol=1e-14)
                                               for x,y in zip(c,r)) else ("missing" if not r else "changed")
                ok &= status=="match"
        extra_fields = [rate,status]
    return ["same" if ok else "different",*tests,left,right,*extra_fields]


if __name__=="__main__":
    suite = os.environ["SUITE"]
    history = suite == "join_history"
    with (root/(suite+".tsv")).open("w") as table:
        writer = csv.writer(table, delimiter="\t", lineterminator="\n")
        header = "boundary case seed result labels counts xyz rng native from_cpp to_cpp cpp_bonds rust_bonds"
        writer.writerow((header + (" rate survivor" if history else "")).split())
        passed = 0
        cases = list(product(("box","sphere"),widths,(123,17),("1","100","1e4","1e7"))) if history else list(product(("box","sphere"),widths,(123,17,1,832)))
        for key in cases:
            row = run(*key)
            assert len(row) == (12 if history else 10)
            writer.writerow([*key[:3],*row])
            print(*key,*row)
            table.flush()
            passed += row[0]=="same"
        assert passed == len(cases),passed
