"""Check the retained membrane trajectories, serial cuts in both directions and native cuts."""
import csv
import os
import shutil
import subprocess
from zipfile import ZipFile
from transfer_site import root, run, rust, cpp


def frames(directory, first, dt, resumed=False):
    with (directory / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    values = {}
    for row in rows:
        step = round(float(row[0])/dt)
        assert abs(float(row[0])-step*dt)<1.e-17
        entry = tuple(map(int,row[1:]))
        assert values.setdefault(step,entry)==entry
    assert sorted(values)==list(range(first,11))
    lines = (directory / "trajectory.xyz").read_text().splitlines()
    poses = {}
    i=0
    while i<len(lines):
        width=int(lines[i])+2
        assert width>=4 and i+width<=len(lines)
        step = int(lines[i+1].split("iteration: ")[1])
        entry = [t.split() for t in lines[i+2:i+width]]
        assert poses.setdefault(step,entry)==entry
        i+=width
    assert sorted(poses)==list(range(first+int(resumed),11))
    return header,values,poses


def observables(directory,dt,start,append_labels=None):
    with (directory/"observables_time.dat").open() as f:
        rows=list(csv.reader(f))
    if append_labels is None:
        labels=rows.pop(0)
        assert labels[0]=="Time (s)"
    else:
        # Stock appends values on resume. The initial label row belongs
        # to the first segment, verified independently against stock.
        labels=append_labels
    values={}
    for row in rows:
        step=round(float(row[0])/dt)
        assert abs(float(row[0])-step*dt)<1.e-17
        assert len(row)==len(labels)
        state=tuple(map(int,row[1:]))
        assert values.setdefault(step,state)==state
    assert sorted(k for k in values if k>start)==list(range(start+1,11))
    return labels,values


def compare(table, case):
    d = root / case
    dt, = [float(line.split("=",1)[1].split()[0])*1.e-6
           for line in (d/"model.inp").read_text().splitlines()
           if line.partition("=")[0].strip().lower()=="timestep"]
    assert dt>0
    labels, expected, positions = frames(d/"DATA",0,dt)
    if case=="bulk":
        # #126 updates relative counters in the original. Require its
        # untouched rows and the actual absolute species at every cut.
        raw=(0,2,1,1,1,1,0,1,1,1,0,0)
        assert expected[0]==(1,1,1,1,1,1,0,1,1,1,0,0)
        for step in range(1,11):
            assert expected[step]==raw
            assert "6 3 1 1 P 0" in (d/f"RESTARTS/restart{step}.dat").read_text().splitlines()
        physical={0:expected[0],**{i:(1,1,1,1,1,0,1,1,1,1,0,0) for i in range(1,11)}}
    else:
        physical=expected
    start=["-f","model.inp","-s","123"]
    if (d/"coords").stat().st_size:
        start.extend(["-c","coords"])
    flags=["--serial-neighbors"] if case in ("localized","contest","plane","switch","single","dual","bulk") else []
    passes=[]
    for tag,first,args in [
        ("fresh",0,start),
        ("paired",1,["-f","model.inp","--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1"]),
        ("alone",2,["-r","RESTARTS/restart2.dat","--cpp-rng","RESTARTS/rng_state2"]),
        ("native",1,["-f","model.inp","-r","cut/restart.rsdat"]),
        ("return",1,[]),
    ]:
        if tag=="native":
            code=run(d,"cut",[rust,*start,*flags,"--until","1","--export-cpp","--out","cut"])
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
            cmd=[cpp,"-r","restart.dat","-s","123"]
            if case=="plane":
                with (dest/"cpp.log").open("w") as out:
                    code=subprocess.run(cmd,cwd=dest,stdout=out,stderr=out,timeout=900).returncode
            else:
                code=run(dest,"cpp",cmd)
            log=dest/"cpp.log"
        else:
            code=run(d,tag,[rust,*args,*flags,"--until","10","--export-cpp","--out",tag])
            log=d/f"{tag}.log"
        print(case,tag,code)
        if code:
            print(log.read_text()[-540:])
            table.writerow([case,tag,code,first,"-","-","-","-"])
            passes.append(False)
            continue
        found,counts,actual=frames(dest/"DATA" if returning else dest,first,dt,returning)
        if (network and case in ("switch","plane")) or case in ("bulk","globe"):
            ref,observed=observables(d/"DATA",dt,0)
            prefix=None
            if returning:
                with (d/"cut/observables_time.dat").open() as f:
                    prefix,*cut=csv.reader(f)
                assert prefix==ref and cut and all(
                    float(r[0]) in (0.,dt) and tuple(map(int,r[1:]))==observed[round(float(r[0])/dt)] for r in cut)
                assert abs(float(cut[-1][0])-dt)<1.e-17
            head,values=observables(dest/"DATA" if returning else dest,dt,first,prefix)
            assert ref==head
            valid=all(values[k]==observed[k] for k in values)
            if case in ("bulk","globe"):
                valid &= values.get(first)==observed[first] or returning
            passes.append(valid)
            print("observables",case,tag,len(values),"match" if valid else values)
        for step in range(first,11):
            pose="-" if step not in actual else int(actual[step]==positions[step])
            same="-"
            if step>first:
                path=f"RESTARTS/rng_state{step}"
                left=(d/path).read_bytes()
                right=(dest/path).read_bytes()
                assert min(len(left),len(right))>=4996
                same=int(left[:4996]==right[:4996])
            checks=[int(found==labels),int(counts[step]==physical[step]),pose,same]
            table.writerow([case,tag,code,step,*checks])
            passes.append(0 not in checks)
            if 0 in checks:
                print(step,checks,counts[step],physical[step])
    return all(passes)


with (root/"surface.tsv").open("w",buffering=1) as f:
    table=csv.writer(f,delimiter="\t",lineterminator="\n")
    table.writerow("case mode exit step labels counts live_pose rng".split())
    network=os.environ.get("SURFACE_SET","cluster")=="network"
    default="switch+plane+single" if network else "implicit+sphere+localized+contest"
    actions=os.environ.get("SURFACE_SET")=="actions"
    reduced=os.environ.get("SURFACE_SET")=="reduced"
    cases=os.environ.get("CASES","sources+rotating" if reduced else "dual" if actions else default).split("+")
    allowed=("switch","plane","single") if network else ("implicit","sphere","localized","contest","plane")
    if actions:
        allowed=("dual","bulk","globe")
    if reduced:
        allowed=("sources","rotating")
    assert all(c in allowed for c in cases)
    for case in cases:
        report="9aan" if reduced else "9aae" if actions else "9aaa" if network else "9zv" if case=="plane" else "9zr"
        with ZipFile(f"rust/reports/{report}/reference.zip") as archive:
            archive.extractall(root,[p for p in archive.namelist() if p.startswith(case+"/")])
    results=[compare(table,case) for case in cases]
    assert all(results)
