"""Check imports of the initial, expanded and fully merged surface models."""
import csv
from hashlib import sha256
from itertools import product
import shutil
from site_switch import cpp, root, rust
from surface_sequence import prepare, run, counts, kinds


def frames(d):
    rows = iter((d/"trajectory.xyz").read_bytes().splitlines())
    result = {}
    for line in rows:
        step = int(next(rows).split()[1])
        xyz = [next(rows) for _ in range(int(line))]
        if step in result:
            assert result[step]==xyz
        result[step] = xyz
    return result


def compare(want,actual,step,sites,copies,foreign=False):
    out = actual/"DATA" if foreign else actual
    header,values = counts(want,sites,copies)
    labels,rows = counts(out,sites,copies)
    assert labels==header
    if foreign and len(rows)==12-step:
        assert rows[-1]==rows[-2]
        rows.pop()
    assert len(rows)==11-step
    ref,other = frames(want),frames(out)
    assert sorted(other)==list(range(step+int(foreign),11))
    for i in range(step,11):
        if rows[i-step]!=values[i-11]:
            return f"counts-{i}"
        if i>step:
            path = f"RESTARTS/rng_state{i}"
            if (actual/path).read_bytes()[:4996]!=(want/path).read_bytes()[:4996]:
                return f"rng-{i}"
        if (i>step or not foreign) and other[i]!=ref[i]:
            return f"xyz-{i}"
    if (out/"final_coords.xyz").read_bytes()!=(want/"final_coords.xyz").read_bytes():
        return "final"
    return "ok"


def check(boundary,case,copies,seed):
    d = root/"-".join(map(str,[boundary,case,copies,seed]))
    sites = prepare(d,boundary,case,copies)
    ref = cpp if boundary=="box" else root/"sphere"
    for i,k in enumerate(kinds[1:]):
        p = d/(k+".inp")
        p.write_text(p.read_text().replace(f"nItr = {21+10*i}","nItr = 11"))
    initial = ["-s",str(seed)]
    if case=="held":
        initial.extend(["-c","start.txt"])
    def serial(label,at=None):
        if at is None:
            return ["--import-cpp",label+"/restart.dat","--cpp-rng",label+"/rng_state"]
        return ["--import-cpp",label+f"RESTARTS/restart{at}.dat","--cpp-rng",label+f"RESTARTS/rng_state{at}"]
    def native(label):
        return ["-r",label+"/restart.rsdat"]
    def solve(name,n,state,end=None,reuse=False):
        args = [rust,"-f","combined.inp" if n==-1 else "model.inp","--out",name]
        if n:
            args.append("--serial-neighbors")
        if n>0:
            for kind in kinds[1:n+1]:
                args.extend(["-a",kind+".inp"])
        if reuse:
            args.append("--serial-add")
        if end is not None:
            args.extend(["--until",str(end),"--export-cpp"])
        run(d,name,[*args,*state])
    def returned(label,cut,control,step,reader=cpp):
        folder = d/label
        folder.mkdir()
        if cut=="fresh":
            shutil.copy(d/cut/f"RESTARTS/restart{step}.dat",folder/"restart.dat")
            shutil.copy(d/cut/f"RESTARTS/rng_state{step}",folder/"rng_state")
        else:
            for name in ("restart.dat","rng_state"):
                shutil.copy(d/cut/name,folder)
        run(folder,"return",[reader,"-r","restart.dat","-s",str(seed)])
        return compare(d/control,folder,step,sites,copies,True)
    def imported(name,n,source,want,step,reuse=False):
        solve(name,n,source,None,reuse)
        status = compare(d/want,d/name,step,sites,copies)
        assert status=="ok",(d,name,status)
    def digest(name):
        return sha256((d/name/"restart.rsdat").read_bytes()).hexdigest()
    run(d,"reference",[ref,"-f","model.inp",*initial])
    solve("parent",0,initial,3)
    solve("direct",3,native("parent"),10)
    imported("from_parent",3,serial("",3),"direct",3)
    previous = "parent"
    for i in range(1,4):
        name = f"p{i}"
        solve(name,i,native(previous),3)
        imported(f"serial{i}",3,serial(name),"direct",3)
        previous = name
    first = returned("immediate","p3","direct",3)
    solve("wait",1,native("parent"),5)
    solve("more",2,native("wait"),7)
    solve("late",3,native("more"),10)
    imported("late_in",3,serial("more"),"late",7)
    imported("resume",3,serial("late/",8),"late",8)
    solve("cut",3,native("more"),8)
    later = returned("later","cut","late",8)
    solve("reuse",3,native("parent"),10,True)
    imported("reuse_in",3,serial("",3),"reuse",3,True)
    imported("reuse_next",3,serial("reuse/",6),"reuse",6,True)
    combined = d/"fresh"
    combined.mkdir()
    for name in ["combined.inp",*(k+".mol" for k in kinds+"M")]:
        shutil.copy(d/name,combined)
    args = ["-s",str(seed)]
    if case=="tips":
        shutil.copy(d/"tips.txt",combined)
        args.extend(["-c","tips.txt"])
    run(combined,"reference",[ref,"-f","combined.inp",*args])
    solve("full",-1,args,10)
    imported("full_in",-1,serial("fresh/",3),"full",3)
    solve("merged_cut",-1,args,3)
    merged = returned("merged","merged_cut","full",3)
    # The historical sphere reader redraws the initial carrier proposal (#9).
    # Pair its self-reload with the fixed reader on exactly the same files.
    current = returned("self","fresh","full",3)
    old = old_back = "-"
    if boundary=="sphere":
        old = returned("old","fresh","full",3,ref)
        old_back = returned("old_back","merged_cut","full",3,ref)
    return [9,first,later,merged,current,old,old_back,digest("direct"),digest("late"),digest("full")]


if __name__=="__main__":
    with (root/"surface_exchange.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("boundary case copies seed imports immediate later merged current old old_back direct_sha late_sha full_sha".split())
        ok = 0
        for boundary,(case,copies),seed in product(("box","sphere"),(("held",1),("free",8),("tips",1)),(123,17,1,832)):
            key = boundary,case,copies,seed
            row = check(*key)
            w.writerow([*key,*row])
            print(*key,*row[:7])
            out.flush()
            ok += row[1:5]==["ok"]*4 and row[5]==row[6]
        assert ok==24,ok
