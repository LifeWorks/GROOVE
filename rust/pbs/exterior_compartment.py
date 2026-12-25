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


def compare(case, both, x, crossing=None, seed=123, scene=None, *, label=None):
    folder = root/f"{case}-{seed if scene else crossing or both}-{x}"
    if crossing and scene:
        folder = root/f"{case}-{seed}-{x}-{crossing}"
    if label is not None:
        folder = root/label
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
    if scene:
        header = header.replace("clat : 0","clat : 3").replace("inr : 2","inr : 3")
        points = scene
    if crossing:
        if not scene:
            header = header.replace("clat : 0","clat : 1").replace("inr : 2","inr : 1")
        header = header.replace("compartmentSiteRho = 0.02", "compartmentSiteRho = 0.09")
        if crossing=="enter":
            header = header.replace("onRate3Dka = 0.0", "onRate3Dka = 10000000").replace("offRatekb = 50.0", "offRatekb = 0")
            points = (("clat",-400-x,0,0),("inr",-400+x+12,-7.7,3.2))
        else:
            header = header.replace("offRatekb = 50.0", "offRatekb = 10000000")
            if crossing == "swap":
                header = header.replace("onRate3Dka = 0.0", "onRate3Dka = 10000000")
            points = (("clat",-400-x-12.7,2.5,-0.24),("inr",-400+x,0,0))
        if scene:
            points = scene
    elif not scene:
        header = header.replace("clat : 0","clat : 2").replace("inr : 2","inr : 0")
        points = (("clat",x,0,0),("clat",x+0.808,10.119,11.698))
    text = header + rules.replace("inr(","clat(") + (rules if both else "") + "end reactions\n"
    (folder/"model.inp").write_text(text)
    (folder/"coords").write_text("".join(
        f"ATOM  {i:5d} COM  {name:4} {i:4d}    {a:8.3f}{b:8.3f}{c:8.3f}\n"
        for i,(name,a,b,c) in enumerate(points,1)))
    args = ["-f","model.inp","-s",str(seed),"-c","coords"]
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
    xyz = first("trajectory.xyz",8*len(points)+2,0)
    rng = next((i for i in range(1,11) if (folder/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
                (folder/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    events=[]
    if scene and x!="cal" and crossing!="swap":
        def distance(u,v):
            return math.sqrt(sum((a-b)**2 for a,b in zip(u,v)))
        for source in ("DATA","rs"):
            records=(folder/source/"trajectory.xyz").read_text().splitlines()[2:50]
            coords=[tuple(map(float,r.split()[1:])) for r in records]
            for start in ({"enter": (24,), "exit": (0,)}.get(crossing, (0,24))):
                bodies=[coords[i+1:i+4] for i in range(start,start+24,8)]
                assert any(all(any(abs(distance(u,v)-x)<0.002 for v in sites)
                               for sites in bodies[1:]) for u in bodies[0])
                assert min(distance(u,v) for u in bodies[1] for v in bodies[2])>=1
        with (folder/"rs/copy_numbers_time.dat").open() as f:
            names,*rows=csv.reader(f)
        for side in ("clat","inr"):
            indices=[i for i,label in enumerate(names) if label.startswith(side+"(") and "!" in label]
            events.append(max(sum(int(r[i]) for i in indices) for r in rows))
    if crossing:
        for d in ("DATA","rs"):
            with (folder/d/"copy_numbers_time.dat").open() as f:
                names,*rows=csv.reader(f)
            side="inr" if crossing=="enter" else "clat"
            free=names.index(side+"(td1)")
            products=[i for i,label in enumerate(names) if label.startswith(side+"(") and "!" in label]
            events.extend([next((i for i,r in enumerate(rows) if int(r[free])==(4 if scene else 2)),"-"),
                           next((i for i,r in enumerate(rows) if any(int(r[j]) for j in products)),"-")])
    return ["same" if count==xyz==rng=="-" else "different", count,xyz,rng,*exchange(folder,seed,("-c","coords")),*events]


def competing(points, distance):
    """Place two different partners beside the same site on each central body."""
    from itertools import product
    def minus(a,b):
        return tuple(x-y for x,y in zip(a,b))
    def norm(a):
        return math.sqrt(sum(x*x for x in a))
    def shift(a,b):
        return tuple(x+y for x,y in zip(a,b))
    def group(name,center,first):
        offsets=[[minus(points[i+s],points[i]) for s in (1,2,3)] for i in range(first,first+24,8)]
        def candidates():
            for a,b,c in product(*offsets):
                # Approach along the respective partner arms. Equal
                # displacements would put the two tips at the same point.
                p,q=[minus(a,tuple(x*(1+distance/norm(v)) for x in v)) for v in (b,c)]
                sep=min(norm(p),norm(q),norm(minus(p,q)))
                if sep<7.5:
                    continue
                # Avoid overlap of unrelated reactive sites.
                poses=[(0,0,0),p,q]
                if any(norm(minus(shift(poses[i],u),shift(poses[j],v)))<1
                       for i in range(3) for j in range(i)
                       for u in offsets[i] for v in offsets[j]):
                    continue
                yield sep,poses
        _,poses=max(candidates())
        return [(name,*shift(center,d)) for d in poses]
    return group("clat",(445,0,0),0)+group("inr",(0,0,0),24)


def verify_competition(folder, row):
    """Keep exact flags and measure every rounded coordinate on each path."""
    assert row[1] == row[3] == "-" and row[4] == 1, (folder, row)

    def frames(path, start):
        lines = (path/"trajectory.xyz").read_text().splitlines()
        assert len(lines) % 50 == 0
        blocks = [lines[i:i+50] for i in range(0, len(lines), 50)]
        if len(blocks) == 12-start and blocks[-1] == blocks[-2]:
            blocks.pop()
        assert len(blocks) == 11-start
        for step, block in enumerate(blocks, start):
            assert int(block[0]) == 48 and block[1] == f"iteration: {step}"
        return [line.split() for block in blocks for line in block[2:]]

    def counts(path):
        with (path/"copy_numbers_time.dat").open() as f:
            _, *values = csv.reader(f)
        return [r[1:] for r in values]

    expected = frames(folder/"rs", 0)
    populations = counts(folder/"rs")
    deltas = []
    for name, rng, start in (("DATA", ".", 0), ("import", "import", 3), ("back/DATA", "back", 4)):
        actual = frames(folder/name, start)
        ref = expected[48*start:]
        assert len(actual) == len(ref)
        assert all(a[0] == b[0] and len(a) == len(b) == 4 for a,b in zip(actual,ref))
        delta = max(abs(float(x)-float(y)) for a,b in zip(actual,ref) for x,y in zip(a[1:],b[1:]))
        assert delta <= 1.000001e-6, (folder, name, delta)
        values = counts(folder/name)
        target = populations[3:] if start else populations
        assert values == target or values == target + [target[-1]]
        for i in range(4 if start else 1,11):
            file = f"RESTARTS/rng_state{i}"
            assert (folder/rng/file).read_bytes()[:4996] == (folder/"rs"/file).read_bytes()[:4996]
        deltas.append(f"{delta:.9g}")
    if row[0] != "same":
        assert any(float(d) for d in deltas)
        row[0] = "rounding"
    return [*row, *deltas]


def competition():
    with (root/"competition.tsv").open("w") as f:
        w=csv.writer(f,delimiter="\t",lineterminator="\n")
        w.writerow("case seed distance result count xyz rng native from_cpp to_cpp outside inside fresh_delta import_delta return_delta".split())
        for seed in (1,17,123,832):
            isolated=[(name,x,y,0) for name,x in (("clat",445),("inr",0)) for y in (-60,0,60)]
            control=compare("held",1,"cal",seed=seed,scene=isolated)
            assert control == ["same","-","-","-",1,1,1], control
            base=root/f"held-{seed}-cal"
            rows=(base/"DATA/trajectory.xyz").read_text().splitlines()[2:50]
            points=[tuple(map(float,r.split()[1:])) for r in rows]
            for case in ("held","cycle"):
                for distance in (1.05,1.5,2.0):
                    scene=competing(points,distance)
                    row=compare(case,1,distance,seed=seed,scene=scene)
                    row=verify_competition(root/f"{case}-{seed}-{distance}",row)
                    print(case,seed,distance,*row)
                    w.writerow([case,seed,distance,*row])
                    f.flush()


def concurrent():
    """Keep two partners at the destination and transfer one remote monomer."""
    with (root/"concurrent.tsv").open("w") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow("case seed distance direction result count xyz rng native from_cpp to_cpp outside inside cpp_cross cpp_bond rs_cross rs_bond fresh_delta import_delta return_delta".split())
        for seed in (1,17,123,832):
            isolated = [(name,x,y,0) for name,x in (("clat",445),("inr",0)) for y in (-60,0,60)]
            assert compare("held",1,"cal",seed=seed,scene=isolated) == ["same","-","-","-",1,1,1]
            rows = (root/f"held-{seed}-cal/DATA/trajectory.xyz").read_text().splitlines()[2:50]
            points = [tuple(map(float,r.split()[1:])) for r in rows]
            for case in ("held", "cycle"):
                for distance in (1.05, 2.0):
                    for direction in ("enter", "exit"):
                        scene = competing(points, distance)
                        if direction == "enter":
                            scene[:3] = [("clat",-401,0,0), *isolated[1:3]]
                        else:
                            scene[3:] = [("inr",-399,0,0), *isolated[4:]]
                        folder = root/f"{case}-{seed}-{distance}-{direction}"
                        row = compare(case,1,distance,direction,seed,scene)
                        print(case,seed,distance,direction,*row)
                        row = verify_competition(folder,row)
                        assert row[9:11] == row[11:13]
                        w.writerow([case,seed,distance,direction,*row])
                        f.flush()


if os.getenv("SUITE") == "wall_crossing":
    from compartment_wall import check
    check(root, compare, competing)
    raise SystemExit

if os.getenv("SUITE") == "multi_crossing":
    from compartment_groups import check
    check(root, compare, competing)
    raise SystemExit

if os.getenv("SUITE")=="concurrent":
    concurrent()
    raise SystemExit

if os.getenv("SUITE")=="competition":
    competition()
    raise SystemExit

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
