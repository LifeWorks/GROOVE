"""Compare free switches, auxiliary states and release on bulk assemblies."""
import csv
import hashlib
from itertools import product
from pathlib import Path
import subprocess
from site_switch import cpp, rust, root, exchange

source=Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp")
base=source.read_text().replace("start parameters","start parameters\n    RNGwrite = 1")
template=Path("sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol").read_text()
pair="A(c) + A(q) <-> A(c!1).A(q!1)"
extras=["x 0.15 0.10 0.05","y -0.1 0.2 -0.2","z 0.3 0.3 0.3","w 0.05 0.2 0.15","v -0.4 -0.1 0.2"]
cases=("open","closed","mirror","gate","hold","free","slow","cat-c","cat-q")


def prepare(d,n,case):
    names="cqxyzwv"[:n]
    text=template+"\n"+"\n".join(extras[:n-2])+"\n"
    text+="".join(f"state = {name}~U~P\n" for name in names)
    (d/"A.mol").write_text(text)
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    activated=case not in ("closed","free","slow")
    initial=[f"{x}~"+("P" if x==names[2] and activated else "U") for x in names]
    expect=[f"{x}~"+("P" if x==names[2] else "U") for x in names[2:]]
    if case=="gate":
        expect[-1]=names[-1]+"~"+("U" if n==3 else "P")
    a=","+",".join(expect) if case!="mirror" else ""
    b=","+",".join(reversed(expect)) if case!="open" else ""
    model=base.replace("A : 2","A : 2("+",".join(initial)+")")
    model=model.replace(pair,f"A(c~U{a}) + A(q~U{b}) <-> A(c~U!1{a}).A(q~U!1{b})")
    if case in ("free","slow","hold"):
        model=model.replace("offRatekb = 1000000000.0","offRatekb = 0")
    if case in ("free","slow"):
        rate="1e10" if case=="free" else "2e6"
        gate="" if n==3 else ",y~U"
        model=model.replace("end reactions",f"A(x~U{gate}) -> A(x~P{gate})\n    rate = {rate}\nend reactions")
    if case.startswith("cat"):
        site=case[-1]
        model=model.replace("offRatekb = 1000000000.0","offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = change")
        model=model.replace("end reactions",f"A({site}~U) -> A({site}~P)\n    rate = 0\n    rxnLabel = change\nend reactions")
    (d/"model.inp").write_text(model)


def frames(folder,n):
    with (folder/"copy_numbers_time.dat").open() as f:
        header,*rows=csv.reader(f)
    assert len(rows) in (11,12) and len(header)==2*n+2
    counts=[list(map(int,r[1:])) for r in rows[:11]]
    data=(folder/"trajectory.xyz").read_bytes().splitlines()
    width=2*(n+1)+2
    assert len(data)>=11*width
    return header,counts,[data[i+2:i+width] for i in range(0,11*width,width)]


def first(a,b):
    return next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),"-")


def run(n,case,seed):
    d=root/f"{n}-{case}-{seed}"
    d.mkdir()
    prepare(d,n,case)
    start=["-c","coords"]
    opts=["--serial-neighbors"]
    args=["-f","model.inp","-s",str(seed),*start]
    for name,cmd in [("cpp",[cpp,*args]),("rust",[rust,*args,*opts,"--out","rs"])]:
        with (d/(name+".log")).open("w") as f:
            if subprocess.run(cmd,cwd=d,stdout=f,stderr=f,timeout=45).returncode:
                return [name+"-failed"]+["-"]*10
    labels,counts,xyz=frames(d/"DATA",n)
    header,values,positions=frames(d/"rs",n)
    for row in values:
        for i in range(n):
            assert sum(row[2*i:2*i+2])+(row[-1] if i<2 else 0)==2
    trace="".join(str(row[-1]) for row in values)
    if case in ("closed","gate"):
        assert trace=="0"*11
    if case=="free":
        assert values[1][5]==2
    rng=next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
              (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    split=exchange(d,seed,start,opts,step=1)
    tests=[int(labels==header),first(counts,values),first(xyz,positions),rng,*split]
    result="same" if tests==[1,"-","-","-",1,1,1] else "different"
    return [result,*tests,trace,"".join(str(r[5]) for r in values),
            hashlib.sha256((d/"rs/restart.rsdat").read_bytes()).hexdigest()]


if __name__=="__main__":
    with (root/"wide_states.tsv").open("w") as f:
        writer=csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow("sites case seed result labels counts xyz rng native from_cpp to_cpp bonds activated restart_sha".split())
        passed=0
        for item in product((3,4,7),cases,(1,17,123,832)):
            row=run(*item)
            print(*item,*row[:-1])
            writer.writerow([*item,*row])
            f.flush()
            passed+=row[0]=="same"
        assert passed==108,passed
