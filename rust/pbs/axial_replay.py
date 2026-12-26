"""Check the retained axial trajectories, serial cuts in both directions and native cuts."""
import csv
import os
import shutil
from zipfile import ZipFile
from transfer_site import root, run, rust, cpp


def frames(directory, first, resumed=False):
    with (directory / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    values = {}
    for row in rows:
        step = round(float(row[0])*1.e7)
        assert abs(float(row[0])-step*1.e-7)<1.e-17
        entry = tuple(map(int,row[1:]))
        assert values.setdefault(step,entry)==entry
    assert sorted(values)==list(range(first,6))
    lines = (directory / "trajectory.xyz").read_text().splitlines()
    assert len(lines)%6==0
    poses = {}
    for i in range(0,len(lines),6):
        assert int(lines[i])==4
        step = int(lines[i+1].split("iteration: ")[1])
        entry = [t.split() for t in lines[i+2:i+6]]
        assert poses.setdefault(step,entry)==entry
    assert sorted(poses)==list(range(first+int(resumed),6))
    return header,values,poses


def compare(table, case):
    d = root / case
    labels, expected, positions = frames(d/"DATA",0)
    start=["-f","model.inp","-s","17","-c","initial.txt"]
    passes=[]
    for tag,first,args in [
        ("fresh",0,start),
        ("paired",1,["-f","model.inp","--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1"]),
        ("alone",2,["-r","RESTARTS/restart2.dat","--cpp-rng","RESTARTS/rng_state2"]),
        ("native",1,["-f","model.inp","-r","cut/restart.rsdat"]),
        ("return",1,[]),
    ]:
        if tag=="native":
            code=run(d,"cut",[rust,*start,"--until","1","--export-cpp","--out","cut"])
            if code:
                print((d/"cut.log").read_text()[-540:])
                passes.append(False)
                break
        dest=d/tag
        returning=tag=="return"
        if returning:
            dest.mkdir()
            for name in ("restart.dat","rng_state"):
                shutil.copy(d/"cut"/name,dest)
            code=run(dest,"cpp",[cpp,"-r","restart.dat","-s","17"])
            log=dest/"cpp.log"
        else:
            code=run(d,tag,[rust,*args,"--until","5","--export-cpp","--out",tag])
            log=d/f"{tag}.log"
        print(case,tag,code)
        if code:
            print(log.read_text()[-540:])
            table.writerow([case,tag,code,first,"-","-","-","-"])
            passes.append(False)
            continue
        found,counts,actual=frames(dest/"DATA" if returning else dest,first,returning)
        for step in range(first,6):
            pose="-" if step not in actual else int(actual[step]==positions[step])
            same="-"
            if step>first:
                path=f"RESTARTS/rng_state{step}"
                left=(d/path).read_bytes()
                right=(dest/path).read_bytes()
                assert min(len(left),len(right))>=4996
                same=int(left[:4996]==right[:4996])
            checks=[int(found==labels),int(counts[step]==expected[step]),pose,same]
            table.writerow([case,tag,code,step,*checks])
            passes.append(0 not in checks)
            if 0 in checks:
                print(step,checks,counts[step],expected[step])
    return all(passes)


with ZipFile("rust/reports/9zj/reference.zip") as archive:
    archive.extractall(root)
with (root/"axial.tsv").open("w",buffering=1) as f:
    table=csv.writer(f,delimiter="\t",lineterminator="\n")
    table.writerow("case mode exit step labels counts live_pose rng".split())
    cases=os.environ.get("CASES","forward+state+arm").split("+")
    assert all(c in ("forward","state","arm") for c in cases)
    results=[compare(table,case) for case in cases]
    assert all(results)
