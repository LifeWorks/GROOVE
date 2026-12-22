"""Rebuild the rate-change trajectories and the two-factor reader comparison from PBS."""
import csv
from io import StringIO
from itertools import product
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
helpers = run_path(str(here.parent/"9er/measure.py"))
digest,table,compare,step = (helpers[k] for k in ("digest","table","compare","event_step"))
early = "59797b6aa19b29cb0821c981e3c3beb31d7810d8"
linked = "b29cbd0e61222a3b2383796bac855ef908d2f827"
binaries = {
    "original":"cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4",
    "release":"c0bf7f8b0e5b535618c324326935479cd90232c805650bfb7ee9030ab3d135d7",
    "center":"61b58628fd6e44ab618b674e01af2d423f20aff950dc218829f27af496a119db",
    "both":"fa8444546d97415818df1518e0358f7a4d60729e46d3ee24eb2496831051e714",
}
jobs = {"original":317716,"release":317717,"center":317722,"both":317723}
names = {"rapid":["mixed","held","rapid"],"mixed":["held","rapid","mixed"],
         "held":["rapid","mixed","held"],"drain":["park","drain","rapid"]}
rates = {"rapid":[1e12]*4,"mixed":[1e11,1e12,5e10,0],"held":[0,1e12,0,1e12],
         "park":[0]*4,"drain":[1e12]*4}
grid = list(product(("box","sphere"),("1","4"),names,("123","61","17","23")))


def through(data,end):
    labels,totals,xyz,events,rng,points = data
    subset = lambda d: {k:v for k,v in d.items() if k<=end}
    return labels,subset(totals),subset(xyz),[e for e in events if step(e)<=end],subset(rng),subset(points)


def check_rates(d,name):
    lines = [s.strip().split("#")[0] for s in (d/name).read_text().splitlines()]
    assert [s[0] for s in lines if "<->" in s and "M(m)" in s]==list("ABCD")
    for key,expected in [("onRate3Dka",[0 if name in ("park","drain") else 1e7]*4),
                         ("offRatekb",rates[name])]:
        assert [float(s.split("=")[1]) for s in lines if s.startswith(key)]==expected


def check_case(d,key,summary):
    shape,copies,policy,seed = key
    n = int(copies)
    def read(path,*args):
        return helpers["read"](path,shape,n,*args)
    def state(p):
        return digest(p/"restart.rsdat")
    def difference(a,b):
        return next((str(i) for i,v in b.items() if a[i]!=v),"-")
    def held(data,i):
        return sum(int(data[1][i][k]) for k in (9,11,13,16))
    data = read(d/"part0",0,False,1)
    original = read(d,0,True)
    assert compare(data,through(original,1),shape=="box")==("-",0.,0.)
    merged = [data[0],dict(data[1]),{},list(data[3])]
    entries = table(d/"edits.tsv")
    assert len(entries)==3
    scores,imports = 0,0
    held_counts = [held(data,1)]
    for phase,(entry,profile) in enumerate(zip(entries,names[policy]),1):
        check_rates(d,profile)
        at,end = 3*phase-2,3*phase+1
        current = d/f"part{phase}"
        prior = d/f"part{phase-1}"
        edited = d/f"edit{phase}"
        transition = read(edited,at,False,at)
        assert not transition[3] and data[2][at]==transition[2][at] and data[1][at]==transition[1][at]
        assert digest(prior/"rng_state")==digest(edited/"rng_state")
        version = (edited/"restart.rsdat").read_bytes().split()[1].decode()
        data = read(current,at,False,end)
        assert data[0]==merged[0] and data[1][at]==transition[1][at] and data[2][at]==transition[2][at]
        merged[1].update(data[1])
        merged[3].extend(data[3])
        previous = helpers["occupancy"]([merged[0],{i:v for i,v in merged[1].items() if i<=at},
                                        {},[e for e in merged[3] if step(e)<=at]],n)
        totals = helpers["occupancy"](merged,n)
        delta = [a-b for a,b in zip(totals,previous)]
        held_counts.append(held(data,end))
        if profile=="park":
            assert not data[3] and held_counts[-1]==held_counts[-2]>0
        if profile=="drain":
            assert held_counts[-1]==0 and delta==[0,held_counts[-2],0]
            assert all(step(e)==at+1 for e in data[3])
        for label in ("native","before","after"):
            suffix = d/f"{label}{phase}"
            assert compare(data,read(suffix,at,False,end))==("-",0.,0.)
            if label=="native":
                assert state(suffix)==state(current)
        old = d/f"old{phase}"
        available = int(old.is_dir())
        actual = ("-",0.,0.)
        if available:
            actual = compare(data,read(old,at,False,end))
            imports += 1
        back = d/f"back{phase}"
        for f in ("restart.dat","rng_state"):
            assert digest(edited/f)==digest(back/f)
        other = through(read(back,at,True),end)
        diffs = [difference(data[k],other[k]) for k in (1,2,4)]
        if diffs[0]=="-":
            xyz,error,dummy = compare(data,other,shape=="box")
            assert diffs==["-",xyz,"-"]
        else:
            assert profile=="drain" and diffs==["5"]*3 and not other[3]
            assert all(v==other[1][at] for v in other[1].values())
            error = dummy = "-"
        assert list(entry.values())==list(map(str,[phase,profile,at,end,version,available,
               *diffs,actual[0],state(current),held_counts[-1],*delta])),(d,entry)
        scores += available and diffs==["-"]*3 and actual[0]=="-"
        yield [d.name,phase,profile,version,held_counts[-2],held_counts[-1],*delta,*diffs,error,dummy,
               available,*actual,state(current)]
    assert list(summary.values())==[*key,",".join(map(str,held_counts)),*map(str,totals),str(imports),
                                    str(scores),state(current)],(d,summary)


def series(root,name,job):
    path = root/f"{job}.bcm11"
    log = (path/"job.log").read_text().splitlines()
    assert log[0]=="Testing "+(early if job<317721 else linked)
    assert digest(path/"cpp")==binaries[name]
    if job>=317721:
        assert "Compiling EXEs/nerdss.cpp" in (path/"build.log").read_text().splitlines()
        assert digest(path/"baseline")==binaries["original"]
    rows = table(path/"surface_timeline.tsv")
    assert len(rows)==len(grid)
    matched = sum(r["exact"]=="3" for r in rows)
    if matched==len(grid):
        assert log[-1]=="exit=0"
    else:
        assert log[-2:]==[f"AssertionError: {matched}","exit=1"]
    out = StringIO()
    writer = csv.writer(out,delimiter="\t",lineterminator="\n")
    writer.writerow(("case phase profile version start end captures breaks repeats count xyz rng "
                     "error dummy imported old_xyz old_error old_dummy final").split())
    for key,r in zip(grid,rows):
        d = path/"-".join(key)
        try:
            writer.writerows(check_case(d,key,r))
        except AssertionError as error:
            raise AssertionError(d) from error
    print(job,name,matched,"out of",len(grid),flush=True)
    return out.getvalue().encode()


def gather(root):
    yield "cycles",helpers["collect"](root,317721,linked,binaries["center"])
    # The old build rules skipped relinking in these two jobs. Keep their
    # results as additional stock controls and check the executable itself.
    assert helpers["collect"](root,317715,early,binaries["original"])==helpers["collect"](root,317691,
        "a505c6117c941bd6aeb2f141d32ba2dd2ddc7819")
    for name,job in jobs.items():
        data = series(root,name,job)
        if name=="original":
            assert series(root,name,317718)==data
        if name=="both":
            assert series(root,name,317714)==data
        yield name,data


if __name__=="__main__":
    for name,data in gather(Path(sys.argv[1])):
        (Path(sys.argv[2])/(name+".tsv")).write_bytes(data)
