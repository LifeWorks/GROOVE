"""Compare bulk assembly turnover at the last stateful site, including serial splits."""
import csv
import os
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root, exchange
from wide_states import base,template,extras,source,pair,first

labels=os.getenv("BODY_LABELS","")
assert labels in ("","distinct","shared","overlap","all")
geometry=os.getenv("BODY_VOLUME","box")
assert geometry in ("box","sphere")
executable=root/"sphere" if geometry=="sphere" else cpp
scope=os.getenv("BODY_CONTROL","full")
assert scope=="full" or (geometry=="sphere" and scope in ("birth","native"))


def prepare(d,n,mode,rate):
    names="cqxyzwv"[:n]
    text=template+"\n"+"\n".join(extras[:n-2])+"\n"
    (d/"A.mol").write_text(text+"".join(f"state = {name}~U~P\n" for name in names))
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    start=",".join(x+"~U" for x in names)
    active=start[:-1]+"P"
    model=base.replace("A : 2",f"A : 2({start})").replace(pair,"A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)")
    if geometry=="sphere":
        original="WaterBox = [321.47, 321.47, 321.47]"
        assert model.count(original)==1
        model=model.replace(original,"isSphere = true\n    sphereR = 160")
    change=f"A({names[-1]}~U) -> A({names[-1]}~P)\n    rate = {rate}"
    if labels in ("overlap","all"):
        model=model.replace("loopCoopFactor = 1","loopCoopFactor = 1\n    observeLabel = net")
    if labels in ("distinct","all"):
        change+="\n    observeLabel = "+("changed" if labels=="distinct" else "net")
    if mode!="loss":
        born=start if mode=="birthU" else active
        change+=f"\n    0 -> A({born})\n    rate = 0.2"
        if labels:
            change+="\n    observeLabel = "+("added" if labels=="distinct" else "net")
    if mode in ("loss","both"):
        change+=f"\n    A({start}) -> 0\n    rate = 2e5"
        if labels:
            change+="\n    observeLabel = "+("lost" if labels=="distinct" else "net")
    (d/"model.inp").write_text(model.replace("end reactions",change+"\nend reactions"))


def invoke(d,name,cmd):
    with (d/(name+".log")).open("w") as log:
        subprocess.run(cmd,cwd=d,stdout=log,stderr=log,check=True,timeout=45)


def counts(path):
    with (path/"copy_numbers_time.dat").open() as f:
        header,*rows=csv.reader(f)
    assert len(rows) in (11,12)
    return header,[list(map(int,r[1:])) for r in rows[:11]]


def live(path):
    lines=(path/"restart.rsdat").read_text().splitlines()
    meta=list(map(int,lines[1].split()))
    if labels:
        assert lines[0].startswith("NERDSS-RS 44 ") and meta[1] in (18,24)
        meta.pop(1)
    _,_,n,_,next_id,*_=meta
    ids=[int(row.split()[0]) for row in lines[3:3+n]]
    assert len(set(ids))==n and all(0<=i<next_id for i in ids)
    return [next_id,*ids]


def run(n,mode,seed,rate):
    d=root/f"{n}-{mode}-{seed}-{rate}"
    d.mkdir()
    prepare(d,n,mode,rate)
    start=["-c","coords"]
    options=["--serial-neighbors"]
    args=["-f","model.inp","-s",str(seed),*start]
    invoke(d,"run",[rust,*args,*options,"--out","rs"])
    header,values=counts(d/"rs")
    if scope!="native":
        invoke(d,"cpp",[executable,*args])
        other,reference=counts(d/"DATA")
    pop=[]
    for r in values:
        assert len(r)==2*n+1
        pop.append(sum(r[:2])+r[-1])
        for i in range(1,n):
            assert sum(r[2*i:2*i+2])+(r[-1] if i==1 else 0)==pop[-1]
        assert all(r[2*i+1]==0 for i in range(n-1))
    ids=live(d/"rs")
    assert len(ids)==pop[-1]+1 and pop[0]==2
    if mode.startswith("birth"):
        assert ids==[ids[0],*range(ids[0])]
    if mode=="loss":
        assert ids[0]==2
    if labels and mode=="both":
        # For simultaneous births and losses the live count alone
        # cannot distinguish removal of an old ID from replacement.
        for step in (2,4,5,6,7,8,9):
            part="sample"+str(step)
            invoke(d,part,[rust,*args,*options,"--until",str(step),"--out",part])
    checks=["na"]*4
    if scope!="native":
        rng=next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
                  (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
        checks=[int(header==other),first(values,reference),rng,
                int((d/"rs/final_coords.xyz").read_bytes()==(d/"DATA/final_coords.xyz").read_bytes())]
    suffix=[]
    for step in (1,3):
        path=d/str(step)
        path.mkdir()
        for name in ("coords","model.inp","A.mol"):
            shutil.copy(d/name,path)
        if scope=="native":
            invoke(path,"split",[rust,*args,*options,"--until",str(step),"--export-cpp","--out","split"])
            invoke(path,"native",[rust,"-f","model.inp",*options,"-r","split/restart.rsdat","--out","native"])
            assert (path/"native/restart.rsdat").read_bytes()==(d/"rs/restart.rsdat").read_bytes()
            native,imported,returned=1,"na","na"
        else:
            for name in ("RESTARTS","rs"):
                (path/name).symlink_to(d/name,target_is_directory=True)
            native,imported,returned=exchange(path,seed,start,options,reference=executable,step=step)
            assert native==1
            if not imported and "requires RX1" in (path/"import.log").read_text():
                imported="RX1"
            if mode=="both":
                assert imported=="RX1"
        suffix.extend((native,imported,returned))
        invoke(path,"reimport",[rust,"-f","model.inp",*options,"--import-cpp","split/restart.dat",
                                "--cpp-rng","split/rng_state","--out","reimport"])
        assert live(path/"reimport")==ids
        for file in ("copy_numbers_time.dat","final_coords.xyz","observables_time.dat"):
            assert (path/"native"/file).read_bytes()==(path/"reimport"/file).read_bytes()
        for i in range(step+1,11):
            assert (path/f"reimport/RESTARTS/rng_state{i}").read_bytes()==(d/f"rs/RESTARTS/rng_state{i}").read_bytes()
    return [pop[-1],ids[0]-2,ids[0]-pop[-1],values[-1][-2],sum(r[-1] for r in values),*checks,*suffix]


with (root/"wide_population.tsv").open("w") as f:
    writer=csv.writer(f,delimiter="\t",lineterminator="\n")
    writer.writerow("sites mode seed rate final births deaths active bonds header counts_diff rng_diff xyz native1 from_cpp1 to_cpp1 native3 from_cpp3 to_cpp3".split())
    modes=("birthU","birthP") if scope=="birth" else ("birthU","birthP","loss","both")
    for item in product((3,4,7),modes,(1,17,123,832),("0","1e6")):
        result=run(*item)
        print(*item,*result)
        writer.writerow([*item,*result])
        f.flush()
