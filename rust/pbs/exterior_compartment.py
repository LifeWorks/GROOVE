"""Compare exterior binding at several distances from the inner sphere."""
import csv
import os
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, rust, root, exchange

templates = Path("sample_inputs/compartment")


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
        writer.writerow("case direction gap result count xyz rng native from_cpp to_cpp cpp_cross cpp_bond rs_cross rs_bond".split())
        for case in ("held","cycle"):
            for direction in ("enter","exit"):
                for gap in (1,2,3,4,5,6):
                    row=compare(case,1,gap,direction)
                    print(case,direction,gap,*row)
                    writer.writerow([case,direction,gap,*row])
                    out.flush()
                    if row[0]=="same" and row[4:7]==[1,1,1] and row[7:9]==row[9:]:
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
