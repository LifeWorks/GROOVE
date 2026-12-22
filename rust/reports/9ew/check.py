"""Check old and new results for both the standard and wall-reflected partner."""
from hashlib import sha256
from pathlib import Path
import sys

from measure import here, measure, prior, revision, runs

table,key = prior["read_table"],prior["key"]


def check():
    files = (here/"tables.sha256").read_text().splitlines()
    assert len(files)==5
    for line in files:
        digest,name = line.split()
        assert sha256((here/name).read_bytes()).hexdigest()==digest
    geometry = table(here/"geometry.tsv")
    previous = table(here.parent/"9eq/geometry.tsv")
    assert len(geometry)==len(previous)==75
    for a,b in zip(geometry,previous):
        assert list(a.values())[:8]==list(b.values())[:8]
        assert all(float(a[k])>1 for k in ("serial_min","physical_min"))
        assert all(float(a[k])<=70+3e-14 for k in ("serial_radius","physical_radius","reflected_radius"))
    assert sum(float(r["first"])<1 for r in geometry)==19
    assert sum(float(r["stock_min"])<1 for r in geometry)==20
    assert sum(float(r["stock_radius"])>70+1e-8 for r in geometry)==74
    assert [r["import_delta"] for r in geometry if r["import_delta"]!="-"]==["0.0"]*56
    good = [r for r in geometry if float(r["stock_min"])>=1]
    assert max(float(r["reflected_delta"]) for r in good)<1.1e-19
    assert sum(float(r["reflected_delta"])==0 for r in good)==53
    for _,_,stem in runs:
        rows = [r for r in geometry if r["set"]==stem]
        for suffix in ("","-reflected"):
            name = stem+suffix+".tsv"
            old = table(here.parent/"9eq"/name)
            new = table(here/name)
            assert [key(r) for r in old]==[key(r) for r in new]==[r["case"] for r in rows]
            changes = 0
            for r,p,g in zip(new,old,rows):
                assert list(r)==list(p)
                assert all(r[k]==p[k] for k in r if k!="xyz")
                if r["xyz"]!=p["xyz"]:
                    changes += 1
                    assert p["xyz"]!="-" and (r["xyz"]=="-" or int(p["xyz"])<int(r["xyz"]))
                if float(g["stock_min"])<1:
                    step = "1" if float(g["first"])<1 else "2"
                    assert r["count"]==r["xyz"]==step and r["rng"]=="2"
                elif suffix:
                    assert r["count"]==r["xyz"]==r["rng"]=="-" and r["cpp"]==r["falls"]
                else:
                    assert r["count"]=="-"
                    assert r["rng"]==("8" if key(r)=="equator-31-3.4-123-3800" else "-")
            assert changes=={"threshold":1,"rings":4,"threshold-reflected":9,"rings-reflected":10}[stem+suffix]
    print("55/55 separated rings with wall reflection, all printed coordinates and MT records")
    print("56 exact unmarked imports, 19 initial conflicts and one later fallback retained")


def verify(root):
    assert measure(root)==(here/"geometry.tsv").read_bytes()
    for n,m,stem in runs:
        for j,s in [(n,""),(m,"-reflected")]:
            assert (root/f"{j}.bcm11/surface_cluster.tsv").read_bytes()==(here/(stem+s+".tsv")).read_bytes()
    for n,score in [(317785,680),(317786,589)]:
        log = (root/f"{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit=0"
        assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==score
    for n,m,stem in [(317787,317764,"exchange"),(317788,317765,"sequence"),(317788,317765,"fresh")]:
        log = (root/f"{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit=0"
        assert (root/f"{n}.bcm11/surface_{stem}.tsv").read_bytes()==(root/f"{m}.bcm11/surface_{stem}.tsv").read_bytes()
    print("Both motion policies, all continuation files and the serial regression verified")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
