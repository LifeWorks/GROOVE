"""Start identical C++ runs with and without stable IDs at iteration zero."""
from collections import Counter
import csv
import os
from pathlib import Path
import re
import shutil
import subprocess
from site_switch import cpp, rust, root

prior=root.parent/os.environ["REFERENCE_JOB"]


def run(path,name,command):
    with (path/(name+".log")).open("w") as log:
        subprocess.run(command,cwd=path,stdout=log,stderr=log,timeout=45,check=True)


def frames(folder,n):
    with (folder/"copy_numbers_time.dat").open() as f:
        header,*data=csv.reader(f)
    counts={}
    for row in data:
        i=round(float(row[0])/3e-7)
        value=tuple(row[1:])
        assert counts.setdefault(i,value)==value
    assert set(counts)==set(range(11))
    # Legacy writer can include retired rows in its total (#7).
    rows=(folder/"trajectory.xyz").read_text().splitlines()
    poses=[]
    steps=[]
    step=None
    for line in rows:
        if line.startswith("iteration:"):
            step=int(line.split()[-1])
            steps.append(step)
            poses.append([])
        elif line.split()[:1]==["A"]:
            poses[-1].append(tuple(line.split()[1:]))
    # A restart from zero writes the initial count but starts XYZ at step 1.
    if steps[-2:]==[10,10]:
        assert poses[-1]==poses[-2]
        steps.pop()
        poses.pop()
    assert steps in (list(range(11)),list(range(1,11)))
    values=[counts[i] for i in steps]
    groups=[]
    for pose,row in zip(poses,values):
        assert len(pose)==(sum(map(int,row[:2]))+int(row[-1]))*(n+1)
        groups.append([tuple(pose[i:i+n+1]) for i in range(0,len(pose),n+1)])
    return header,values[-10:],groups[-10:]


def compare(row):
    tag="-".join(row[k] for k in ("sites","mode","seed","rate"))
    n=int(row["sites"])
    d=root/tag
    src=prior/tag
    d.mkdir()
    for name in ("A.mol","model.inp","coords"):
        shutil.copy(src/name,d)
    run(d,"start",[rust,"-f","model.inp","-c","coords","-s",row["seed"],
                   "--serial-neighbors","--until","0","--export-cpp","--out","start"])
    original=(d/"start/restart.dat").read_bytes()
    assert b"currItr = 0\n" in original
    plain,count=re.subn(rb" RX1 [^\n]+",b"",original)
    assert count==1
    expected=frames(src/"rs",n)
    fresh=frames(src/"DATA",n)
    for name,text,control in [("tagged",original,expected),("plain",plain,fresh)]:
        side=d/name
        side.mkdir()
        (side/"restart.dat").write_bytes(text)
        shutil.copy(d/"start/rng_state",side)
        run(side,"return",[cpp,"-r","restart.dat","-s",row["seed"]])
        actual=frames(side/"DATA",n)
        if name=="plain":
            assert actual==control, (tag,name)
        else:
            # write_traj precedes SerialIds::finish. At retirement only,
            # the transient order is still that of the original writer.
            assert actual[:2]==control[:2]
            transient=[]
            previous=0
            for i,(seen,want) in enumerate(zip(actual[2],control[2]),1):
                data=(side/f"RESTARTS/restart{i}.dat").read_bytes()
                record,=re.findall(rb" RX1 ([^\n]+)",data)
                _,step,cursor,live,*fields=map(int,record.split())
                assert i==step and live==len(want)
                assert fields[:live]==sorted(set(fields[:live]))
                retired=cursor-live
                assert retired>=previous
                if seen!=want:
                    assert retired>previous and seen==fresh[2][i-1] and Counter(seen)==Counter(want)
                    transient.append(i)
                previous=retired
            assert previous==int(row["deaths"])
        assert (side/"DATA/final_coords.xyz").read_bytes()==(src/("rs" if name=="tagged" else "DATA")/"final_coords.xyz").read_bytes()
        for i in range(1,11):
            file=f"RESTARTS/rng_state{i}"
            assert (side/file).read_bytes()[:4996]==(src/"rs"/file).read_bytes()[:4996]
    assert expected[:2]==fresh[:2]
    changed=[i for i,(a,b) in enumerate(zip(expected[2],fresh[2]),1) if a!=b]
    if not changed:
        assert not transient
        return [tag,1,1,"-","-","-","-"]
    i=changed[0]
    a,b=expected[2][i-1],fresh[2][i-1]
    assert Counter(a)==Counter(b)
    order=",".join(str(a.index(body)) for body in b)
    different=next((j for j,(a,b) in enumerate(zip(expected[2],fresh[2]),1) if Counter(a)!=Counter(b)),"-")
    assert transient==[i] and different==i+1
    return [tag,1,1,i,order,different,transient[0]]


with (prior/"wide_population.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t"))
assert len(rows)==96
with (root/"origin.tsv").open("w") as f:
    writer=csv.writer(f,delimiter="\t",lineterminator="\n")
    writer.writerow("case tagged plain first_order serial_permutation first_pose tagged_order".split())
    for row in rows:
        if row["mode"]=="both":
            record=compare(row)
            print(*record)
            writer.writerow(record)
            f.flush()
