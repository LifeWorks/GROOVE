"""Validate rate sources and surface releases across immediate and delayed edits."""
from csv import DictReader
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/"9em"))
from check import suffix, outputs

solver = "f65d878e685e8511240f94df7bbc7720511a9ced"
first = "f5cd750f4983500b8aedefdc72a82bb8e34ef758"
probe = "7d851e6bb72d017ce14f4f67a41b99363dfc667d"


def load(name,digest):
    table = here/(name+".tsv")
    assert sha256(table.read_bytes()).hexdigest()==digest
    with table.open() as f:
        rows = list(DictReader(f,delimiter="\t"))
    grid = product(("box","sphere"),(("near","1"),("tips","1"),("held","1"),("free","8")),("123","17","1","832"),("keep","stop"))
    assert [list(r.values())[:5] for r in rows]==[[b,c,n,s,m] for b,(c,n),s,m in grid]
    assert all(r["native"]=="6" and r["imports"]=="7" and r["second"]=="ok" for r in rows)
    return rows


def verify(root,rows):
    def job(n,rev=solver,exitcode=0,count=None):
        d = root/f"{n}.bcm11"
        log = (d/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]==f"exit={exitcode}"
        if count:
            assert sum(int(line.split()[3]) for line in log if line.startswith("test result: ok."))==count
        return d
    job(317575,count=661)
    job(317576,count=572)
    assert sha256((job(317577)/"surface_exchange.tsv").read_bytes()).hexdigest()=="8426ddf9f856e25e2ec3064e3515bd8a76c14b233169a03aef837696c14011c7"
    assert sha256((job(317578)/"rigid_rates.tsv").read_bytes()).hexdigest()=="d075eb287fec40b5cc0b71af2c05bc9c864311cdcdfbcbc32ccba12180adda02"
    stock = job(317579,first,1)
    diagnostic = job(317580,probe)
    for d,label in [(stock,"original"),(diagnostic,"diagnostic")]:
        assert (d/"surface_rates.tsv").read_bytes()==(here/(label+".tsv")).read_bytes()
    source = diagnostic/"reference/src/reactions/functions_implicitlipid.cpp"
    line = "    if (ka == 0.0) return 1.0 - exp(-kb * h);\n"
    assert source.read_text().count(line)==1
    assert sha256(source.read_text().replace(line,"").encode()).hexdigest()=="0d9f035feef9096e9570e7d102f298f39159d414d0ca45ac7151970deedd9104"
    for row in rows:
        name = "-".join(list(row.values())[:5])
        d,old = diagnostic/name,stock/name
        def save(label):
            return (d/label/"restart.rsdat").read_bytes()
        def fp(label):
            return save(label).decode().splitlines()[1].split()[0]
        for stage in ("direct","late"):
            assert sha256(save(stage)).hexdigest()==row[stage+"_sha"]
            assert save(stage)==(old/stage/"restart.rsdat").read_bytes()
        assert save("late")==save("resume")
        for i,version in enumerate(row["versions"].split(","),1):
            p = f"p{i}"
            assert save(f"n{i}")==save("direct")
            lines = save(p).decode().splitlines()
            assert lines[0].split()[1]==version
            text = (d/p/"restart.dat").read_text()
            params = text.split("implicitLipidsParams = ")[1].splitlines()[0]
            assert params.split(" BR1 ")[1].split()==[fp(p),fp("parent") if version=="40" else fp(p)]
            if i==1:
                assert " SA1 " not in params
            else:
                assert params.split(" SA1 ")[1].split()[:2]==[fp(p),"1"]
            if version=="40":
                assert fp("parent") in lines
            suffix(d/"direct",d/f"s{i}",1)
        suffix(d/"direct",d/"original",1)
        suffix(d/"late",d/"late_in",4)
        suffix(d/"direct",d/"immediate",1,True)
        suffix(d/"late",d/"later",6,True)
        suffix(old/"late",old/"later",6,True)
        for f in ("restart.dat","rng_state"):
            assert (d/"immediate"/f).read_bytes()==(old/"immediate"/f).read_bytes()
        if row["first"]=="ok":
            suffix(old/"direct",old/"immediate",1,True)
        else:
            _,old_counts,_ = outputs(old/"immediate/DATA")
            _,new_counts,_ = outputs(d/"immediate/DATA")
            assert old_counts[0]==new_counts[0]
            assert all(int(v[9])==1 for v in old_counts)
            assert all(int(v[9])==0 for v in new_counts[1:])
            assert all(int(v[0])==int(old_counts[0][0])+1 for v in new_counts[1:])
    print("Verified native cuts, BR1 sources, SA1 clocks, all returns and the one-line diagnostic")


if __name__=="__main__":
    stock = load("original","f3e62a6342826da5c64fdf30056f2b466c00b5f4f04ed0b42fdbf1a85c1e3546")
    diagnostic = load("diagnostic","aff1872810903182b64758c9cc974523cb11076f296529a4bb4930675d58ab53")
    pending = released = bound = 0
    for a,b in zip(stock,diagnostic):
        assert dict(a,first="ok")==b
        assert a["versions"] in ("40,40,40,40,40","10,11,11,11,11")
        if a["versions"].startswith("40"):
            assert a["mode"]=="keep" and a["case"] in ("near","free")
            pending += 5
        now,later = [a[k].split(",") for k in ["ab_am","delayed"]]
        assert len(now)==10 and len(later)==7 and now[0]==later[0]
        assert now[1]==later[1]=="0+0"
        assert (now[0]=="1+0")==(a["case"]=="tips")
        bound += now[0]=="1+0"
        held = now[0]=="0+1"
        released += held
        assert a["first"]==("counts-2" if held else "ok")
    assert (pending,released,bound)==(60,14,16)
    print("64 sequences, 60 v40 cuts, 384 native restores, 448 imports, 128 diagnostic returns, 14 original differences")
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),stock)
