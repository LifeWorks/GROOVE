"""Reconstruct per-rod histories, coordinate errors and serial exchange from PBS output."""
import csv
from hashlib import sha256
from io import StringIO
from itertools import product
from math import dist, hypot
from pathlib import Path
import sys
from runpy import run_path

jobs = {
    317661:"2bed265a820952981144312d6c0f4ec3ce87f330",
    317663:"adda68e105385cfb6122d51a844992811b3a78c9",
    317669:"b5557babfdfa1c00bc6ce916b0ac0adec05c7043",
    317670:"730ff3181dc3d4aa4206fc268f8c0299dff9685b",
    317666:"67199dba27912b09b24f810737f68f68a609837d",
}


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def poses(path,step,count,shape):
    text = (path/f"RESTARTS/restart{step}.dat").read_text()
    block = text.split("#All Molecules")[1].split("#All Complexes")[0]
    coords = [tuple(map(float,line.split())) for line in block.splitlines()
              if len(line.split())==3 and "." in line]
    assert len(coords)==2+3*count
    for c,a,b in zip(coords[2::3],coords[3::3],coords[4::3]):
        assert max(abs(dist(c,p)-.1) for p in (a,b))<1e-8
        assert abs(dist(a,b)-.2)<1e-8
        if shape=="sphere":
            assert max(hypot(*p) for p in (c,a,b))<=70+1e-8
    return coords


def read(path,shape,n,at=0,foreign=False,end=10,capacity=None,single=False):
    out = path/"DATA" if foreign else path
    if capacity is None:
        capacity = 3300 if shape=="sphere" else 11900
    with (out/"copy_numbers_time.dat").open() as f:
        labels,*lines = csv.reader(f)
    values = {}
    for t,*counts in lines:
        i = round(float(t)*1e7)
        assert abs(float(t)*1e7-i)<1e-8 and (i not in values or values[i]==counts)
        values[i] = counts
        if single:
            m,a,am,ma = map(int,counts)
            assert m+ma==capacity and am+ma==a==n and 0<=m<=capacity
            continue
        m,a,am,b,bm,c,cm,d,dm,ma,ab,mb,bc,mc,ad,cd,md = map(int,counts)
        assert a==b==c==d==n==am+ma==bm+mb==cm+mc==dm+md
        assert m+ma+mb+mc+md==capacity
        assert ab==bc==ad==cd==0
    assert sorted(values)==list(range(at,end+1))
    total = n if single else 4*n
    frames = {}
    it = iter((out/"trajectory.xyz").read_bytes().splitlines())
    for line in it:
        assert int(line)==3*total
        i = int(next(it).split()[1])
        frame = [next(it) for _ in range(int(line))]
        assert frames.setdefault(i,frame)==frame
    assert sorted(frames)==list(range(at+int(foreign and at>0),end+1))
    events = (out/"assoc_dissoc_time.dat").read_bytes().splitlines()
    states = {i:(path/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(at+1,end+1)}
    assert all(len(v)==4996 for v in states.values())
    coordinates = {i:poses(path,i,total,shape) for i in states}
    return labels,values,frames,events,states,coordinates


def event_step(row):
    return int(row.split(b",")[0].split(b":")[1])


def occupancy(data,n,single=False):
    groups = 1 if single else 4
    products = (3,) if single else (9,11,13,16)
    held,seen = set(),set()
    captures = breaks = repeats = 0
    for step,counts in data[1].items():
        for line in data[3]:
            if event_step(line)!=step:
                continue
            _,action,label,idx,site,m,j,ms = line.decode().split(",")
            idx = int(idx)
            assert 1<=idx<=groups*n and label=="ABCD"[(idx-1)//n]
            assert (site,m,j,ms)==("1","M","0","0")
            if action=="BOND":
                assert idx not in held
                captures += 1
                repeats += idx in seen
                held.add(idx)
                seen.add(idx)
            else:
                assert action=="BREAK" and idx in held
                breaks += 1
                held.remove(idx)
        assert [sum((idx-1)//n==i for idx in held) for i in range(groups)]==[
            int(counts[k]) for k in products]
    assert captures+breaks==len(data[3])
    return captures,breaks,repeats


def compare(base,other,omit=False):
    assert base[0]==other[0]
    for i in (1,4):
        assert all(base[i][k]==v for k,v in other[i].items())
    step = min(other[1])
    assert other[3]==[line for line in base[3] if event_step(line)>step
                      and (not omit or b",BREAK," in line)]
    first = next((str(k) for k,v in other[2].items() if base[2][k]!=v),"-")
    sizes = [(dist(p,q),k) for k,v in other[5].items() for p,q in zip(base[5][k][2:],v[2:])]
    carrier = max(dist(p,q) for k,v in other[5].items() for p,q in zip(base[5][k][:2],v[:2]))
    return first,max(sizes)[0],carrier


def verify(d,row):
    shape = row["shape"]
    n = int(row["copies"])
    rust = read(d/"full",shape,n)
    other = read(d,shape,n,foreign=True)
    assert occupancy(rust,n)==tuple(int(row[k]) for k in ("captures","releases","rebindings"))
    assert digest(d/"full/restart.rsdat")==row["final"]
    first,err,carrier = compare(rust,other,shape=="box")
    assert (row["count"],row["xyz"],row["rng"])==("-",first,"-")
    changes = table(d/"exchange.tsv")
    assert [r["step"] for r in changes]==["1","4","7"]
    exact = 0
    for change in changes:
        at = int(change["step"])
        prefix = f"step{at}"
        assert digest(d/(prefix+"-native")/"restart.rsdat")==row["final"]
        assert compare(rust,read(d/(prefix+"-native"),shape,n,at))==("-",0.,0.)
        orig = read(d/(prefix+"-old"),shape,n,at)
        own = compare(rust,read(d/(prefix+"-own"),shape,n,at))
        # Use the complete Rust event list for incoming restarts. The serial
        # plane omits BOND rows, even on runs with the correct occupancy.
        incoming = compare((*other[:3],rust[3],*other[4:]),orig)
        back = compare(rust,read(d/(prefix+"-back"),shape,n,at,True),shape=="box")
        assert list(change.values())[1:]==[own[0],"-",incoming[0],"-","-",back[0],"-"]
        exact += own[0]==incoming[0]==back[0]=="-"
        yield [d.name,at,*[row[k] for k in ("captures","releases","rebindings")],
               len(other[3]),first,err,carrier,*own,*incoming,*back,row["final"]]
    assert int(row["cuts"])==3 and int(row["exact"])==exact


def controls(d,rows):
    previous = d.parents[1]/"317661.bcm11"/d.name
    shape,copies,_,_ = d.name.split("-")
    n = int(copies)
    rust = read(previous/"full",shape,n)
    original = read(d,shape,n,foreign=True)
    metadata = table(d/"control.tsv")
    assert len(metadata)==3
    for row,meta in zip(rows,metadata):
        at = row[1]
        prefix = f"step{at}"
        legacy = d/(prefix+"-v10")
        assert digest(legacy/"restart.rsdat")==meta["v10"]==digest(previous/"full/restart.rsdat")
        assert compare(rust,read(legacy,shape,n,at))==("-",0.,0.)
        self_read = read(d/(prefix+"-control"),shape,n,at,True)
        solo = compare(original,self_read)
        cross = compare(self_read,read(d/(prefix+"-back"),shape,n,at,True))
        assert list(meta.values())==[str(at),meta["v10"],solo[0],"-",cross[0],"-"]
        version = (d/prefix/"restart.rsdat").read_bytes().split()[1].decode()
        yield [*row,version,*solo,*cross,meta["v10"]]


def collect(root,job,revision=None,reference="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"):
    with_controls = revision is not None or job==317670
    path = root/f"{job}.bcm11"
    log = (path/"job.log").read_text().splitlines()
    assert log[0]=="Testing "+(revision or jobs[job])
    assert digest(path/"cpp")==reference
    cases = table(path/"surface_cycles.tsv")
    assert len(cases)==48
    out = StringIO()
    writer = csv.writer(out,delimiter="\t",lineterminator="\n")
    extra = " layout cpp_self self_error self_dummy compared compared_error compared_dummy old_final" if with_controls else ""
    writer.writerow(("case step captures releases rebindings cpp_events xyz error dummy own own_error own_dummy incoming in_error in_dummy returned out_error out_dummy final"+extra).split())
    matches = 0
    for params,row in zip(product(("box","sphere"),("1","4"),("rapid","mixed","held"),("123","61","17","23")),cases):
        assert tuple(list(row.values())[:4])==params
        d = path/"-".join(params)
        try:
            writer.writerows(controls(d,verify(d,row)) if with_controls else verify(d,row))
        except AssertionError as e:
            raise AssertionError(d) from e
        matches += row["xyz"]=="-" and row["exact"]=="3"
    if matches==48:
        assert log[-1]=="exit=0"
    else:
        assert log[-2:]==[f"AssertionError: {matches}","exit=1"]
    print(job,matches,"of 48 exact across all directions",flush=True)
    return out.getvalue().encode()


def rings(root):
    measure = run_path(str(Path(__file__).resolve().parents[1]/"9eq/measure.py"))["measure"]
    return measure(root,((317682,317683,"threshold"),(317680,317681,"rings")),jobs[317670])


if __name__=="__main__":
    (Path(sys.argv[2])/"geometry.tsv").write_bytes(rings(Path(sys.argv[1])))
    for j in jobs:
        (Path(sys.argv[2])/f"{j}.tsv").write_bytes(collect(Path(sys.argv[1]),j))
