"""Add competing rods to a finite implicit surface in three batches."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, rust, root

fixtures = Path("rust/tests/fixtures")
kinds = "ABCD"


def prepare(d, boundary, case, copies):
    d.mkdir()
    sphere = boundary == "sphere"
    templates = Path("sample_inputs/testAdd") / ("sphere/1" if sphere else "box")
    for kind in kinds+"M":
        source = kind if kind in "MAB" else "B"
        template = (templates/(source+".mol")).read_text().replace("Name    = B","Name    = "+kind)
        (d/(kind+".mol")).write_text(template)
    src = ("sphere_rod/small-" + ("capture" if case=="held" else "free") if sphere
           else "add/" + ("occupied" if case=="held" else "free")+"-before")
    model = (fixtures/(src+".inp")).read_text().replace("start parameters","start parameters\n    RNGwrite = 1")
    model = model.replace("A : 1",f"A : {copies}")
    (d/"model.inp").write_text(model)
    if case=="held":
        shutil.copy(fixtures/(src+".txt"),d/"start.txt")
    for i,kind in enumerate(kinds[1:]):
        text = (fixtures/"add/occupied-after.inp").read_text().replace("B : 1",f"{kind} : {copies}").replace("B(",kind+"(")
        text = text.replace("nItr = 21",f"nItr = {21+10*i}")
        if case=="tips":
            text = text.replace("onRate3DMacro = 0.05","onRate3Dka = 1e5").replace("offRateMacro = 1 #","offRatekb = 0 #")
        pair = text.split("### A+B")[1].split("### B+M")[0]
        if kind=="C":
            text = text.replace("A(a","B(b")
        if kind=="D":
            text = text.replace("### B+M",pair.replace("A(a","C(b")+"### B+M")
        (d/(kind+".inp")).write_text(text)
        for block in ("molecules","reactions"):
            end = "end "+block
            model = model.replace(end,text.split("start "+block)[1].split(end)[0]+end)
    (d/"combined.inp").write_text(model)
    if case=="tips":
        rows = [f"ATOM  {i:5d} COM    {k} {i:5d}    {x:8.3f}{0.:8.3f}{0.:8.3f}"
                for i,(k,x) in enumerate(zip(kinds,(0.,1.25,2.5,-1.25)),1)]
        (d/"tips.txt").write_text("\n".join(rows)+"\n")
    return int(model.split("M : ")[1].split()[0])


def run(d,label,command,timeout=60):
    with (d/(label+".log")).open("w") as log:
        status = subprocess.run(command,cwd=d,stdout=log,stderr=log,timeout=timeout).returncode
    if status:
        raise RuntimeError(f"{d} {label} {status}")


def counts(d,sites,copies):
    with (d/"copy_numbers_time.dat").open() as f:
        header,*rows = csv.reader(f)
    values = [list(map(int,r[1:])) for r in rows]
    for m,a,am,b,bm,c,cm,e,em,ma,ab,mb,bc,mc,ae,ce,me in values:
        assert m+ma+mb+mc+me==sites
        assert a+ab+ae==am+ma==b+ab+bc==bm+mb==c+bc+ce==cm+mc==e+ae+ce==em+me==copies
    return header,values


def coords(d):
    rows = iter((d/"trajectory.xyz").read_text().splitlines())
    result = []
    for row in rows:
        next(rows)
        result.append([next(rows) for _ in range(int(row))])
    return result


def delta(a,b):
    if len(a)==len(b)+1 and a[-1]==a[-2]:
        a = a[:-1]
    assert len(a)==len(b), (len(a),len(b))
    return next((i for i,(l,r) in enumerate(zip(a,b)) if l!=r),"-")


def compare(d,boundary,case,copies,seed,sites):
    reference = cpp if boundary=="box" else root/"sphere"
    args = ["-f","combined.inp","-s",str(seed)]
    if case=="tips":
        args.extend(["-c","tips.txt"])
    run(d,"comparison",[rust,*args,"--serial-neighbors","--out","combined"])
    run(d,"reference",[reference,*args])
    l,r = d/"DATA",d/"combined"
    left_header,left = counts(l,sites,copies)
    right_header,right = counts(r,sites,copies)
    assert len(right)==11
    rn = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
               (r/f"RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    links = [sum(row[j] for j in (10,12,14,15)) for row in right]
    return [int(left_header==right_header),delta(left,right),delta(coords(l),coords(r)),rn,max(links)]


def sequence(d,case,copies,seed,sites,mode):
    def solve(label,n,parent,stop):
        args = [rust,"-f","model.inp","--out",label,"--until",str(stop)]
        if n:
            args.extend(["-r",parent+"/restart.rsdat"])
            for kind in kinds[1:n+1]:
                args.extend(["-a",kind+".inp"])
            if mode=="reuse":
                args.append("--serial-add")
            if mode!="native":
                args.append("--serial-neighbors")
        else:
            args.extend(["-s",str(seed)])
            if case=="held":
                args.extend(["-c","start.txt"])
        run(d,label,args)
        return (d/label/"restart.rsdat").read_bytes()
    solve("parent",0,None,3)
    direct = solve("direct",3,"parent",10)
    previous = "parent"
    versions = []
    for i in range(1,4):
        name = f"p{i}"
        prefix = solve(name,i,previous,3)
        versions.append(prefix.split()[1].decode())
        assert solve(f"n{i}",3,name,10)==direct
        previous = name
    solve("wait",1,"parent",5)
    solve("more",2,"wait",7)
    late = solve("late",3,"more",10)
    solve("cut",3,"more",8)
    assert solve("resume",3,"cut",10)==late
    bound = []
    for name,length in [("direct",8),("late",4)]:
        _,rows = counts(d/name,sites,copies)
        assert len(rows)==length
        bound.append(sites-rows[-1][0])
    return [",".join(versions),4,*bound,sha256(direct).hexdigest(),sha256(late).hexdigest()]


def main():
    with (root/"surface_sequence.tsv").open("w") as f, (root/"surface_fresh.tsv").open("w") as g:
        w,v = (csv.writer(out,delimiter="\t",lineterminator="\n") for out in (f,g))
        w.writerow("boundary case copies seed mode versions native bound delayed direct_sha late_sha".split())
        v.writerow("boundary case copies seed header counts xyz rng paired".split())
        matched = 0
        for boundary,(case,copies),seed in product(("box","sphere"),(("held",1),("free",8),("tips",1)),(123,17,1,832)):
            key = (boundary,case,copies,seed)
            name = "-".join(map(str,key))
            for mode in ("native","cells","reuse"):
                d = root/(name+"-"+mode)
                sites = prepare(d,boundary,case,copies)
                row = sequence(d,case,copies,seed,sites,mode)
                w.writerow([*key,mode,*row])
                f.flush()
            row = compare(d,*key,sites)
            v.writerow([*key,*row])
            matched += row[:4]==[1,"-","-","-"]
            print(*key,*row)
            g.flush()
        assert matched==24,matched


if __name__=="__main__":
    main()
