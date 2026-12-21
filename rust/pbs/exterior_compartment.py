"""Compare exterior binding at several distances from the inner sphere."""
import csv
import os
import math
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, rust, root, exchange

templates = Path("sample_inputs/compartment")


def verify_crossing(folder, row):
    """Classify the first discrepancy and verify every Rust center and restart."""
    result, count, first, rng, native, imported, returned, cross, bond, *rs = row
    assert count==rng=="-" and native==1 and rs==[cross,bond]
    def frames(directory):
        lines=(folder/directory/"trajectory.xyz").read_text().splitlines()
        return [[line.split() for line in lines[i+2:i+18]] for i in range(0,len(lines),18)]
    serial, native_frames = frames("DATA"),frames("rs")
    for frame in native_frames:
        for name,*coords in frame[::8]:
            radius=math.hypot(*map(float,coords))
            assert radius>=400-1e-6 if name=="clat" else radius<=400+1e-6
    def error(a,b):
        assert len(a)==len(b)
        assert all(u[0]==v[0] for u,v in zip(a,b))
        return max(abs(float(x)-float(y)) for u,v in zip(a,b) for x,y in zip(u[1:],v[1:]))
    delta=max(error(a,b) for a,b in zip(serial,native_frames))
    radii=["-","-"]
    if delta<=1.000001e-6:
        if delta:
            row[0]="rounding"
        assert imported==1
        if returned!=1:
            assert returned==0 and delta
            actual=frames("back/DATA")
            assert len(actual) in (7,8)
            assert all(error(a,b)<=1.000001e-6 for a,b in zip(actual,native_frames[4:]))
            assert error(actual[-1],native_frames[-1])<=1.000001e-6
    else:
        # #87. At first divergence the second bound center is inside
        # the C++ sphere. Rust mirrors the rigid body as a whole.
        assert folder.name in {f"held-exit-{i}" for i in (1,2,3)}
        assert 0<cross<bond<first and returned==0
        a,b=serial[first],native_frames[first]
        assert a[8][0]==b[8][0]=="clat"
        radii=[math.hypot(*map(float,f[8][1:])) for f in (a,b)]
        assert radii[0]<400<radii[1] and abs(sum(radii)-800)<2e-6
        shift=[float(y)-float(x) for x,y in zip(a[8][1:],b[8][1:])]
        assert all(abs(float(y)-float(x)-d)<2.1e-6 for u,v in zip(a,b)
                   for x,y,d in zip(u[1:],v[1:],shift))
        if first==3:
            assert imported==0 and "wrong compartment side" in (folder/"import.log").read_text()
        else:
            assert imported==1
            assert (folder/"DATA/final_coords.xyz").read_bytes()==(folder/"back/DATA/final_coords.xyz").read_bytes()
        row[0]="wall-87"
    # Check the C++ return even when its coordinates depart from the Rust wall.
    assert all((folder/f"back/RESTARTS/rng_state{i}").read_bytes()[:4996]==
               (folder/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(4,11))
    with (folder/"back/DATA/copy_numbers_time.dat").open() as f:
        actual=[r[1:] for r in list(csv.reader(f))[1:]]
    with (folder/"rs/copy_numbers_time.dat").open() as f:
        expected=[r[1:] for r in list(csv.reader(f))[4:]]
    assert actual==expected or actual==expected+[expected[-1]]
    return [*row,f"{delta:.9g}",*radii]


def compare(case, both, x, crossing=None):
    folder = root/f"{case}-{crossing or both}-{x}"
    folder.mkdir()
    shutil.copy(templates/"clat.mol", folder)
    second = (templates/"clatComp.mol").read_text().replace("clatComp","inr")
    (folder/"inr.mol").write_text(second)
    lines = (templates/"clath_compartment.inp").read_text().splitlines()
    changes = Path(f"rust/tests/fixtures/compartment/pair1_{case}.case").read_text().split("---")[0]
    for entry in changes.splitlines():
        index, value = entry.split(" ",1)
        lines[int(index)] = value
    header, rules = "\n".join(lines).split("    ### Clathrin reactions inside")
    rules = rules.split("\n",1)[1].split("end reactions")[0]
    header = header.replace("start parameters","start parameters\n    RNGwrite = 1")
    if crossing:
        header = header.replace("clat : 0","clat : 1").replace("inr : 2","inr : 1")
        header = header.replace("compartmentSiteRho = 0.02", "compartmentSiteRho = 0.09")
        if crossing=="enter":
            header = header.replace("onRate3Dka = 0.0", "onRate3Dka = 10000000").replace("offRatekb = 50.0", "offRatekb = 0")
            points = (("clat",-400-x,0,0),("inr",-400+x+12,-7.7,3.2))
        else:
            header = header.replace("offRatekb = 50.0", "offRatekb = 10000000")
            points = (("clat",-400-x-12.7,2.5,-0.24),("inr",-400+x,0,0))
    else:
        header = header.replace("clat : 0","clat : 2").replace("inr : 2","inr : 0")
        points = (("clat",x,0,0),("clat",x+0.808,10.119,11.698))
    text = header + rules.replace("inr(","clat(") + (rules if both else "") + "end reactions\n"
    (folder/"model.inp").write_text(text)
    (folder/"coords").write_text("".join(
        f"ATOM  {i:5d} COM  {name:4} {i:4d}    {a:8.3f}{b:8.3f}{c:8.3f}\n"
        for i,(name,a,b,c) in enumerate(points,1)))
    args = ["-f","model.inp","-s","123","-c","coords"]
    for name,cmd in [("cpp",[cpp,*args]),("rust",[rust,*args,"--out","rs"])]:
        with (folder/(name+".log")).open("w") as out:
            rc = subprocess.run(cmd,cwd=folder,stdout=out,stderr=out,timeout=45).returncode
        if rc:
            return [name+"-failed", "-", "-", "-", 0, 0, 0]
    def first(name, width, skip):
        a,b = [(folder/d/name).read_bytes().splitlines()[skip:] for d in ("DATA","rs")]
        assert len(a)==12*width and len(b)==11*width and a[-width:]==a[-2*width:-width]
        return next((i//width for i,(u,v) in enumerate(zip(a,b)) if u!=v),"-")
    count = first("copy_numbers_time.dat",1,1)
    xyz = first("trajectory.xyz",18,0)
    rng = next((i for i in range(1,11) if (folder/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
                (folder/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    events=[]
    if crossing:
        for d in ("DATA","rs"):
            with (folder/d/"copy_numbers_time.dat").open() as f:
                names,*rows=csv.reader(f)
            side="inr" if crossing=="enter" else "clat"
            free=names.index(side+"(td1)")
            products=[i for i,label in enumerate(names) if label.startswith(side+"(") and "!" in label]
            events.extend([next((i for i,r in enumerate(rows) if int(r[free])==2),"-"),
                           next((i for i,r in enumerate(rows) if any(int(r[j]) for j in products)),"-")])
    return ["same" if count==xyz==rng=="-" else "different", count,xyz,rng,*exchange(folder,123,("-c","coords")),*events]


if os.getenv("SUITE")=="crossing":
    matches = 0
    bound = set()
    with (root/"crossing.tsv").open("w") as out:
        writer=csv.writer(out,delimiter="\t",lineterminator="\n")
        writer.writerow("case direction gap result count xyz rng native from_cpp to_cpp cpp_cross cpp_bond rs_cross rs_bond max_delta cpp_radius rs_radius".split())
        for case in ("held","cycle"):
            for direction in ("enter","exit"):
                for gap in (1,2,3,4,5,6):
                    row=compare(case,1,gap,direction)
                    row=verify_crossing(root/f"{case}-{direction}-{gap}",row)
                    print(case,direction,gap,*row)
                    writer.writerow([case,direction,gap,*row])
                    out.flush()
                    if row[0] in ("same","rounding","wall-87"):
                        matches += 1
                        if row[7]!="-" and row[8]!="-" and row[8]>row[7]:
                            bound.add((direction,case))
    assert matches==24, matches
    assert len(bound)==4, bound
    raise SystemExit

with (root/"exterior.tsv").open("w") as out:
    writer = csv.writer(out,delimiter="\t",lineterminator="\n")
    writer.writerow("case both x result count xyz rng native from_cpp to_cpp".split())
    matches = 0
    for case in ("held","cycle"):
        for both in (0,1):
            for x in (440, 420, 405, 402):
                row=compare(case,both,x)
                print(case,both,x,*row)
                writer.writerow([case,both,x,*row])
                out.flush()
                matches += row[0]=="same" and row[-3:]==[1,1,1]
    assert matches==16, matches
