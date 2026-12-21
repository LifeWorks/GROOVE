"""Compare exterior binding at several distances from the inner sphere."""
import csv
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, rust, root, exchange

templates = Path("sample_inputs/compartment")


def compare(case, both, x):
    folder = root/f"{case}-{both}-{x}"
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
    header = header.replace("clat : 0","clat : 2").replace("inr : 2","inr : 0")
    text = header + rules.replace("inr(","clat(") + (rules if both else "") + "end reactions\n"
    (folder/"model.inp").write_text(text)
    (folder/"coords").write_text(f"ATOM      1 COM  clat    1    {x:8.3f}   0.000   0.000\n"
                                 f"ATOM      2 COM  clat    2    {x+0.808:8.3f}  10.119  11.698\n")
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
    return ["same" if count==xyz==rng=="-" else "different", count,xyz,rng,*exchange(folder,123,("-c","coords"))]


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
