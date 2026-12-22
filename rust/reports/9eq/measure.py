"""Independently reconstruct the spherical sweep and continuation evidence."""
from csv import DictReader, reader, writer
from hashlib import sha256
from io import StringIO
from math import dist, hypot
from pathlib import Path

here = Path(__file__).resolve().parent
revision = "7a842c72387b28d7bb1b0376a5a1e3078350b622"
jobs = ((317633,317634,"threshold"),(317635,317636,"rings"))
binaries = ("cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4",
            "bf079c2231d49742ac13074cd67aeab8f08329592385522aeba773d7fa37726d")


def read_table(p):
    with p.open() as f:
        return list(DictReader(f,delimiter="\t"))


def key(row):
    return "-".join(row[k] for k in ("region","n","r","seed","sites"))


def poses(folder,step,n):
    contents = (folder/f"RESTARTS/restart{step}.dat").read_text()
    block = contents.split("#All Molecules")[1].split("#All Complexes")[0]
    positions = [list(map(float,l.split())) for l in block.splitlines() if len(l.split())==3 and "." in l]
    assert len(positions)==2+3*(n+1)
    return positions[2:]


def geometry(folder,n):
    tip = []
    radius = []
    frames = []
    for i in range(1,11):
        coords = poses(folder,i,n)
        for center,a,b in zip(coords[::3],coords[1::3],coords[2::3]):
            assert abs(dist(a,b)-0.2)<1e-8
            assert max(abs(dist(p,center)-0.1) for p in [a,b])<1e-8
        tip.append(min(dist(coords[1],b) for b in coords[4::3]))
        radius.append(max(hypot(*p) for p in coords))
        frames.append(coords)
    return (tip,radius,frames)


def delta(left,right):
    return max(abs(a-b) for l,r in zip(left,right) for x,y in zip(l,r) for a,b in zip(x,y))


def outputs(path,n,step=0,foreign=False):
    out = path/"DATA" if foreign else path
    with (out/"copy_numbers_time.dat").open() as f:
        labels,*rows = reader(f)
    counts = {}
    for t,*rest in rows:
        k = round(float(t)*1e7)
        assert abs(float(t)*1e7-k)<1e-8 and (k not in counts or counts[k]==rest)
        counts[k] = rest
        m,a,u,b,v,ma,ab,mb = map(int,rest)
        assert ab==0 and a==1==u+ma and b==n==v+mb and m+ma+mb==3800
    assert sorted(counts)==list(range(step,11))
    traj = iter((out/"trajectory.xyz").read_bytes().splitlines())
    frames = {}
    for line in traj:
        k = int(next(traj).split()[1])
        assert int(line)==3*(n+1)
        positions = [next(traj) for _ in range(int(line))]
        assert k not in frames or frames[k]==positions
        frames[k] = positions
    assert sorted(frames)==list(range(step+int(foreign and step>0),11))
    mt = {i:(path/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(step+1,11)}
    assert all(len(s)==4996 for s in mt.values())
    return labels,counts,frames,mt


def compare(ref,other):
    assert ref[0]==other[0]
    return [next((str(i) for i in sorted(part) if part[i]!=base[i]),"-")
            for base,part in zip(ref[1:],other[1:])]


def sweeps(d,mode):
    log = (d/(mode+".log")).read_text().splitlines()
    trace = [list(map(int,t.split()[1:])) for t in log if t.startswith("sweep ")]
    assert all(1<=i<=10 and c>0 and s==(5 if c>30 else 1) and 0<=k<=100 for i,c,s,k in trace)
    return [max((t[j] for t in trace),default=0) for j in (1,2,3)]+[sum(t[-1]==100 for t in trace)]


def verify(d,row):
    n = int(row["n"])
    for mode,names in [("serial",["visits","steps","attempts","falls"]),
                       ("physical",["pairs","divisions","retries","fallback"])]:
        folder = d/mode
        oracle = outputs(folder,n)
        assert max(int(v[-3])+int(v[-1]) for v in oracle[1].values())==int(row[mode])
        assert sweeps(d,mode)==[int(row[k]) for k in names]
        for at in (1,3):
            native = d/f"{mode}-{at}-native"
            assert (native/"restart.rsdat").read_bytes()==(folder/"restart.rsdat").read_bytes()
            for name in (native,d/f"{mode}-{at}-import"):
                assert compare(oracle,outputs(name,n,at))==["-"]*3
    target = outputs(d/"serial",n)
    actual = outputs(d,n,foreign=True)
    result = [row[k] for k in ("count","xyz","rng")]
    assert result==compare(target,actual)
    assert (d/"cpp.log").read_text().count("Now try pairs")==int(row["cpp"])
    gap = None
    if "1" not in result[::2]:
        imports = compare(target,outputs(d/"original",n,1))
        returns = compare(target,outputs(d/"back",n,1,True))
        assert imports[::2]==["-","-"] and returns[::2]==result[::2]
        recorded = read_table(d/"exchange.tsv")
        assert [list(t.values()) for t in recorded]==[["import",*imports],["return",*returns]]
        gap = delta([poses(d/"serial",i,n) for i in range(2,11)],
                    [poses(d/"original",i,n) for i in range(2,11)])
    else:
        assert not (d/"exchange.tsv").exists()
    return gap


def measure(root,jobs=jobs,revision=revision):
    out = StringIO()
    table = writer(out,delimiter="\t",lineterminator="\n")
    table.writerow(("set case first second stock_min stock_radius reflected_min reflected_radius "
                    "serial_min serial_radius physical_min physical_radius stock_delta reflected_delta "
                    "import_delta").split())
    for job,control,name in jobs:
        pair = []
        for k,j in enumerate((job,control)):
            base = root/f"{j}.bcm11"
            log = (base/"job.log").read_text().splitlines()
            assert log[0]=="Testing "+revision
            assert sha256((base/"cpp").read_bytes()).hexdigest()==binaries[k]
            rows = read_table(base/"surface_cluster.tsv")
            assert len(rows)==(24 if name=="threshold" else 51)
            exact = sum([r[x] for x in ("count","xyz","rng")]==["-"]*3 for r in rows)
            if exact==len(rows):
                assert log[-1]=="exit=0"
            else:
                assert log[-2:]==[f"AssertionError: {exact}","exit=1"]
            pair.append((base,rows))
        for a,b in zip(pair[0][1],pair[1][1]):
            assert list(a.values())[:15]==list(b.values())[:15]
            ds = [base/key(a) for base,_ in pair]
            one,two = ds
            for f in ("start.txt","model.inp","A.mol","B.mol","M.mol","physical/restart.rsdat","serial/restart.rsdat"):
                assert (one/f).read_bytes()==(two/f).read_bytes()
            gap = verify(one,a)
            assert gap==verify(two,b)
            n = int(a["n"])
            old,ref,serial,physical = [geometry(d,n) for d in [one,two,one/"serial",one/"physical"]]
            for tips,radii,_ in (serial,physical):
                assert min(tips)>1-1e-8 and max(radii)<=70+1e-8
            row = [name,key(a),old[0][0],old[0][1]]
            for tips,radii,_ in (old,ref,serial,physical):
                row += [min(tips),max(radii)]
            row.extend((delta(old[2],serial[2]),delta(ref[2],serial[2]),gap if gap is not None else "-"))
            table.writerow(row)
    return out.getvalue().encode()
