"""Verify pre-addition stages on both references and the final solver."""
from csv import DictReader
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/"9em"))
from check import mt, outputs, suffix

solver = "415cceb919fe5b3a0cbc5affa85fb8ac11e26ea0"
early = "a7a25130d149931ef5c3633c22e571fec5682b45"
driver = "ad83102578897e3b99694cdac7384afba7d31620"


def load(name,h):
    path = here/(name+".tsv")
    assert sha256(path.read_bytes()).hexdigest()==h
    with path.open() as f:
        rows = list(DictReader(f,delimiter="\t"))
    grid = product(("box","sphere"),(("held","1"),("free","8")),("123","17","1","832","23","61","99","314"))
    assert [list(row.values())[:4] for row in rows]==[[b,c,n,s] for b,(c,n),s in grid]
    for r in rows:
        assert r["native"]=="9" and r["imports"]=="12"
        v = "8" if r["boundary"]=="box" else "22"
        assert r["versions"].split(",")==[v]*4+["11"]*3
        assert r["fresh"]==r["park"]==r["active"]==r["grown"]=="ok"
        assert r["bound"] in ("0","1") and (r["case"]=="held" or r["bound"]=="0")
        assert all(len(bytes.fromhex(r[k+"_sha"]))==32 for k in ("direct","pulsed","active","later"))
    return rows


def verify(root,rows):
    def job(n,rev=solver,tests=None):
        p = root/f"{n}.bcm11"
        log = (p/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]==f"exit={int(n==317596)}"
        if tests:
            assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok."))==tests
        return p
    for n,tests in [(317587,664),(317588,575),(317600,668),(317601,579)]:
        job(n,early if n<317600 else solver,tests)
    assert (job(317589,early)/"surface_exchange.tsv").read_bytes()==(job(317602)/"surface_exchange.tsv").read_bytes()
    old,diagnostic,rerun = job(317596,driver),job(317597,driver),job(317605)
    for p in (old,diagnostic,rerun):
        table = "original" if p==old else "diagnostic"
        assert (here/(table+".tsv")).read_bytes()==(p/"surface_prefix.tsv").read_bytes()
        if p!=old:
            text = (p/"reference/src/reactions/functions_implicitlipid.cpp").read_text()
            fix = "    if (ka == 0.0) return 1.0 - exp(-kb * h);\n"
            assert text.count(fix)==1
            assert sha256(text.replace(fix,"").encode()).hexdigest()=="0d9f035feef9096e9570e7d102f298f39159d414d0ca45ac7151970deedd9104"
    for row in rows:
        name = "-".join(list(row.values())[:4])
        d,stock = rerun/name,old/name
        def state(label):
            return (d/label/"restart.rsdat").read_bytes()
        for stage in ("direct","pulsed","active","later"):
            assert sha256(state(stage)).hexdigest()==row[stage+"_sha"]
            for p in (diagnostic/name,stock):
                assert state(stage)==(p/stage/"restart.rsdat").read_bytes()
        h,c,f = outputs(d/"fresh")
        labels,counts,xyz = outputs(d/"DATA")
        assert labels==h and counts[:-1]==c and counts[-1]==c[-1] and xyz==f
        assert (d/"fresh/final_coords.xyz").read_bytes()==(d/"DATA/final_coords.xyz").read_bytes()
        assert all(mt(d/"fresh",i)==mt(d,i) for i in range(1,11))
        for i,v in enumerate(row["versions"].split(","),1):
            p = f"p{i}"
            lines = state(p).decode().splitlines()
            assert lines[0].split()[1]==v
            fp = lines[1].split()[0]
            raw = (d/p/"restart.dat").read_text().split("implicitLipidsParams = ")[1].splitlines()[0]
            if i<=4:
                assert raw.split(" BR1 ")[1].split()==[fp,fp] and " SA1 " not in raw
                assert state(p).splitlines()[2:]==state("parent").splitlines()[2:]
            else:
                assert raw.split(" SA1 ")[1].split()==[fp,"1"] and " BR1 " not in raw
            assert state(f"n{i}")==state("direct")
            suffix(d/"direct",d/f"s{i}",1)
        assert state("active_split")==state("active") and state("split")==state("later")
        for target,source,t in [("direct","original",1),("active","active_import",4),("later","after",4),("later","read",6)]:
            suffix(d/target,d/source,t)
        for target,source,t in [("parked","held_back",1),("pulsed","pulse_back",3),("active","active_back",4),("later","grown_back",6)]:
            suffix(d/target,d/source,t,True)
            for f in ("restart.dat","rng_state"):
                assert (d/source/f).read_bytes()==(stock/source/f).read_bytes()
            if source!="pulse_back" or row["bound"]=="0":
                suffix(stock/target,stock/source,t,True)
        bound = int(row["bound"])
        for folder,expected in [(d/"parked",[bound]*10),(d/"pulsed",[bound]+[0]*7),
                                (stock/"pulse_back/DATA",[bound]*9)]:
            _,values,_ = outputs(folder)
            assert [int(v[-1]) for v in values]==expected
            assert all(int(v[0])+int(v[-1])==int(values[0][0])+bound for v in values)
        assert state("released").decode().splitlines()[1].split()[1]=="4"
    print("Validated all 224 prefix identities, raw files, native splits, returned trajectories and the #179 control")


if __name__=="__main__":
    old = load("original","68ee37405c75f2cefafb96690c48422eb79181adbb3af8138d39e42087f073f2")
    rows = load("diagnostic","58c941792b5a79fafc15c94fe5f9cd74ff20d20b4e39b48c007299b867471bb6")
    for a,b in zip(old,rows):
        assert a["pulse"]==("count-4" if a["bound"]=="1" else "ok")
        assert dict(a,pulse="ok")==b
    assert [sum(int(r["bound"]) for r in rows if r["boundary"]==b) for b in ("box","sphere")]==[6,4]
    print("32 cases, 288 native splits, 384 imports, 128 diagnostic returns and 10 original differences")
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows)
