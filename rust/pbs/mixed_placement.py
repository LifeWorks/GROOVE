"""Initial exclusion for three soluble point types with two unequal radii."""
import csv
from itertools import product
from math import dist
from pathlib import Path
import subprocess

root=Path.cwd().parent
fixture=Path("rust/tests/fixtures/fiber/competition")
base=(fixture/"transfer.inp").read_text()
base=base.replace("939.993,939.993,939.993","32,32,32")
for kind,n in zip("ARB",(18,21,24)):
    base=base.replace(f"{kind} : 1\n",f"{kind} : {n}\n")

def frame(path):
    with path.open() as f:
        assert int(next(f))==126 and next(f).split()==["iteration:","0"]
        rows=[next(f).split() for _ in range(126)]
    assert rows[::2]==rows[1::2]
    assert [r[0] for r in rows[::2]]==list("A"*18+"R"*21+"B"*24)
    return [tuple(map(float,r[1:])) for r in rows[::2]]

def run(order,seed):
    d=root/f"{order}-{seed}"
    d.mkdir()
    for kind in "ARB":
        model=(fixture/(kind+".mol")).read_text().replace("isPromoter = true","isPromoter = false")
        model=model.replace("20.0,0.0,0.0","20.0,20.0,20.0")
        (d/(kind+".mol")).write_text(model)
    ar,rr=((1.25,1.85) if order=="small-A" else (1.85,1.25))
    text=base.replace("sigma = 2.0",f"sigma = {rr}",1).replace("sigma = 2.0",f"sigma = {ar}",1)
    (d/"model.inp").write_text(text)
    bare=text.split("start reactions")[0]+"start reactions\nend reactions\n"
    (d/"bare.inp").write_text(bare)
    rust=root/"cargo/debug/nerdss-rs"
    for name,cmd in [("raw",[rust,"-f","bare.inp","--until","0","--out","raw"]),
                     ("rs",[rust,"-f","model.inp","--serial-neighbors","--out","rs"]),
                     ("cpp",[root/"cpp","-f","model.inp"])]:
        with (d/(name+".log")).open("w") as log:
            subprocess.run([*cmd,"-s",str(seed)],cwd=d,stdout=log,stderr=log,timeout=30,check=True)
    raw,rs,cpp=[frame(d/name/"trajectory.xyz") for name in ("raw","rs","DATA")]
    def contacts(points):
        return sum(dist(points[i],points[j]) < (ar if i<18 else rr)-2e-6
                   for i in range(39) for j in range(39,63))
    def moved(points):
        return sum(a!=b for a,b in zip(raw,points))
    assert not contacts(rs)
    assert all(abs(x)<=16 for p in rs for x in p)
    return [contacts(raw),moved(rs),moved(cpp),contacts(rs),contacts(cpp),int(rs==cpp)]

with (root/"placement.tsv").open("w") as f:
    w=csv.writer(f,delimiter="\t",lineterminator="\n")
    w.writerow("order seed raw_contacts rust_moved cpp_moved rust_contacts cpp_contacts same".split())
    for case in product(("small-A","small-R"),range(1,25)):
        result=run(*case)
        w.writerow([*case,*result])
        print(*case,*result)
        f.flush()
