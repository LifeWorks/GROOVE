"""Ordered surface rate replacements interleaved with additions of C and D."""
import csv
from hashlib import sha256
from itertools import product
import shutil
from site_switch import cpp, root, rust
from surface_sequence import prepare, run, counts
from surface_exchange import compare

changes = ("first","C.inp","middle","D.inp","last")


def setup(d,boundary,case,copies,mode):
    sites = prepare(d,boundary,case,copies)
    path = d/"model.inp"
    model = path.read_text()
    add = (d/"B.inp").read_text()
    for block in ("molecules","reactions"):
        end = "end "+block
        model = model.replace(end,add.split("start "+block)[1].split(end)[0]+end)
    path.write_text(model)
    for j,name in enumerate(["C.inp","D.inp"]):
        p = d/name
        p.write_text(p.read_text().replace(f"nItr = {31+10*j}","nItr = 11"))
    if case=="held":
        base = (d/"start.txt").read_text().strip()
        (d/"start.txt").write_text(base+"\nATOM      2 COM    B     2       0.000   0.000   0.000\n")
    elif case!="free":
        (d/"start.txt").write_text("ATOM      1 COM    A     1       0.000   0.000   0.000\n"
                                   "ATOM      2 COM    B     2       1.250   0.000   0.000\n")
    am,ab,_ = [line.strip() for line in model.splitlines() if "<->" in line]
    bc = next(line.strip() for line in (d/"C.inp").read_text().splitlines() if "<->" in line)
    def rate(name,rows):
        body = "start reactions\n"
        for formula,k,off,macro in rows:
            ka,kb = ("onRate3DMacro","offRateMacro") if macro else ("onRate3Dka","offRatekb")
            body += f"    {formula}\n    {ka} = {k}\n    {kb} = {off}\n"
        (d/name).write_text(body+"end reactions\n")
    rate("first",[(ab,"100" if mode=="keep" else "0","0",False),(am,"10","0",False)])
    rate("middle",[(bc,"0.2","1",True),(am,"0","0",False)])
    rate("last",[(ab,"0.05","1e12",True),(am,"0","1e12",False)])
    return sites


def check(boundary,case,copies,seed,mode):
    d = root/"-".join(map(str,[boundary,case,copies,seed,mode]))
    sites = setup(d,boundary,case,copies,mode)
    start = ["-s",str(seed)]
    if case!="free":
        start.extend(["-c","start.txt"])
    def solve(name,n,state,end=None):
        args = [rust,"-f","model.inp","--serial-neighbors","--out",name]
        for f in changes[:n]:
            args.extend(["-a",f])
        if end is not None:
            args.extend(["--until",str(end),"--export-cpp"])
        run(d,name,[*args,*state])
    def state(name):
        return (d/name/"restart.rsdat").read_bytes()
    def native(label):
        return ["-r",label+"/restart.rsdat"]
    def serial(label):
        return ["--import-cpp",label+"/restart.dat","--cpp-rng",label+"/rng_state"]
    def imported(name,source,target,step):
        solve(name,5,source)
        result = compare(d/target,d/name,step,sites,copies)
        assert result=="ok",(d,name,result)
    def returned(label,writer,target,step):
        folder = d/label
        folder.mkdir()
        for f in ("restart.dat","rng_state"):
            shutil.copy(d/writer/f,folder)
        run(folder,"return",[cpp,"-r","restart.dat","-s",str(seed)])
        return compare(d/target,folder,step,sites,copies,True)
    run(d,"reference",[cpp,"-f","model.inp",*start])
    solve("parent",0,start,1)
    solve("direct",5,native("parent"),10)
    imported("original",["--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1","--cpp-stage","0"],"direct",1)
    prior = "parent"
    versions = []
    for n in range(1,6):
        name = f"p{n}"
        solve(name,n,native(prior),1)
        versions.append(state(name).split()[1].decode())
        solve(f"n{n}",5,native(name))
        assert state("direct")==state(f"n{n}"),(d,name)
        imported(f"s{n}",serial(name),"direct",1)
        prior = name
    first = returned("immediate","p5","direct",1)
    solve("wait",2,native("parent"),4)
    solve("late",5,native("wait"),10)
    imported("late_in",serial("wait"),"late",4)
    solve("cut",5,native("wait"),6)
    solve("resume",5,native("cut"))
    assert state("late")==state("resume")
    second = returned("later","cut","late",6)
    def stats(name):
        _,rows = counts(d/name,sites,copies)
        return ",".join(f"{r[10]}+{r[9]}" for r in rows)
    return [",".join(versions),stats("direct"),stats("late"),6,7,first,second,
            sha256(state("direct")).hexdigest(),sha256(state("late")).hexdigest()]


if __name__=="__main__":
    with (root/"surface_rates.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("boundary case copies seed mode versions ab_am delayed native imports first second direct_sha late_sha".split())
        ok = 0
        for boundary,(case,copies),seed,mode in product(("box","sphere"),(("near",1),("tips",1),("held",1),("free",8)),(123,17,1,832),("keep","stop")):
            key = boundary,case,copies,seed,mode
            row = check(*key)
            w.writerow([*key,*row])
            print(*key,*row[:7])
            out.flush()
            ok += row[5:7]==["ok","ok"]
        assert ok==64,ok
