"""Check the finite surface extension grids and optionally their native and serial traces."""
from csv import DictReader, reader
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
solver = "a9a1e629ae1dc7b9a11499bfc77134ed3919f7ea"
driver = "e73b2c8a39a42f13ac9d9543c216cdfea15bd9da"
grid = list(product(("box","sphere"),(("held",1),("free",8),("tips",1)),(123,17,1,832)))
keys = [(b,c,str(n),str(seed)) for b,(c,n),seed in grid]
modes = ("native","cells","reuse")
refs = {"cpp":"cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4",
        "sphere":"c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b"}


def table(name,h):
    path = here/(name+".tsv")
    assert sha256(path.read_bytes()).hexdigest()==h
    with path.open() as f:
        rows = list(DictReader(f,delimiter="\t"))
    width = 5 if name=="sequence" else 4
    result = {tuple(list(r.values())[:width]):r for r in rows}
    assert len(result)==len(rows)
    return result


def checked(runs,number,rev):
    job = runs/f"{number}.bcm11"
    log = (job/"job.log").read_text().splitlines()
    assert log[0]=="Testing "+rev and log[-1]=="exit=0"
    return job,log


def counts(d):
    with (d/"copy_numbers_time.dat").open() as f:
        header,*rows = reader(f)
    return header,[tuple(map(int,r[1:])) for r in rows]


def bodies(d):
    lines = iter((d/"trajectory.xyz").read_bytes().splitlines())
    frames = {}
    for line in lines:
        step = int(next(lines).split()[1])
        frame = [next(lines) for _ in range(int(line))]
        if step in frames:
            assert frames[step]==frame
        frames[step]=frame
    return frames


def physical(d,n,sites):
    header,rows = counts(d)
    assert len(header)==18
    for m,a,am,b,bm,c,cm,e,em,ma,ab,mb,bc,mc,ae,ce,me in rows:
        assert m+ma+mb+mc+me==sites
        assert a+ab+ae==am+ma==b+ab+bc==bm+mb==c+bc+ce==cm+mc==e+ae+ce==em+me==n
    return rows


def raw(job,serial,batches):
    held = 0
    for key in keys:
        b,c,copies,_ = key
        n = int(copies)
        sites = (11900 if b=="box" else 3300) if c=="held" else 3755
        base = job/("-".join(key)+"-reuse")
        left,right = base/"DATA",base/"combined"
        header,foreign = counts(left)
        assert header==counts(right)[0]
        native = physical(right,n,sites)
        assert len(native)==11 and foreign in (native,native+[native[-1]])
        assert max(sum(r[i] for i in [10,12,14,15]) for r in native)==int(serial[key]["paired"])
        assert bodies(left)==bodies(right) and len(bodies(left))==11
        for i in range(1,11):
            path = f"RESTARTS/rng_state{i}"
            mt = (right/path).read_bytes()[:4996]
            assert len(mt)==4996 and mt==(base/path).read_bytes()[:4996]
        for mode in modes:
            d = job/("-".join((*key,mode)))
            row = batches[(*key,mode)]
            def state(name):
                return (d/name/"restart.rsdat").read_bytes()
            previous = state("parent").splitlines()
            assert previous[0].split()[1]==(b"8" if b=="box" else b"22")
            used = sites-counts(d/"parent")[1][-1][0]
            if c=="held":
                held += used
            for i in range(1,4):
                prefix = state(f"p{i}").splitlines()
                assert prefix[0].split()[1]==b"11" and prefix[1].split()[1:3]==[b"3",str(n*(i+1)).encode()]
                assert previous[3:3+n*i]==prefix[3:3+n*i]
                assert prefix[3+n*(i+1)]==b"3" and prefix[4+n*(i+1)].count(b"1")==used
                previous = prefix
                assert state(f"n{i}")==state("direct")
            assert state("resume")==state("late")
            for stage,count,h,field in [("direct",8,"direct_sha","bound"),("late",4,"late_sha","delayed")]:
                assert sha256(state(stage)).hexdigest()==row[h]
                values = physical(d/stage,n,sites)
                assert len(values)==count and sites-values[-1][0]==int(row[field])
            assert state("direct").splitlines()[3+4*n]==b"3"
            assert state("late").splitlines()[3+4*n]==b"7"
            if mode=="cells":
                other = job/("-".join((*key,"native")))
                for stage in ["direct","late"]:
                    for f in ["trajectory.xyz","rng_state","copy_numbers_time.dat"]:
                        assert (d/stage/f).read_bytes()==(other/stage/f).read_bytes()
    assert held==18
    print("Verified every split and final digest, 18 occupied parent boundaries and 240 serial MT states")


if __name__=="__main__":
    serial = table("fresh","b7aa209a0021c26763403d675566db90a982aa09ed67bf51daddbf737c713831")
    batches = table("sequence","9c9644498dce86deaa0c0d35f26155be480b6ae2a36220d5fafd93627ff55b64")
    assert list(serial)==keys and list(batches)==[(*key,m) for key in keys for m in modes]
    for key,r in serial.items():
        assert r["header"]=="1" and r["counts"]==r["xyz"]==r["rng"]=="-"
        assert (int(r["paired"])>0)==(key[1]=="tips")
    for r in batches.values():
        assert r["native"]=="4" and r["versions"]=="11,11,11"
        assert all(len(bytes.fromhex(r[name]))==32 for name in ("direct_sha","late_sha"))
    print("24 fresh C++ controls, 72 extension sequences, 216 v11 prefixes and 288 native splits")
    if len(sys.argv)>1:
        runs = Path(sys.argv[1])
        for number,count in [(317558,657),(317559,568)]:
            job,log = checked(runs,number,solver)
            assert sum(int(line.split()[3]) for line in log if line.startswith("test result: ok."))==count
        job,_ = checked(runs,317560,driver)
        for name,h in refs.items():
            assert sha256((job/name).read_bytes()).hexdigest()==h
        for name in ("fresh","sequence"):
            assert (here/(name+".tsv")).read_bytes()==(job/("surface_"+name+".tsv")).read_bytes()
        raw(job,serial,batches)
