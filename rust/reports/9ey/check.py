"""Compare each v43 carrier with the earlier v8 and unchanged v22 results."""
from collections import Counter
from pathlib import Path
import sys

from measure import here, jobs, measure, previous, revision

digest,table = previous["digest"],previous["table"]
baseline = here.parent/"9ex"


def check():
    lines = (here/"tables.sha256").read_text().splitlines()
    assert len(lines)==4
    for line in lines:
        sha,name = line.split()
        assert digest(here/name)==sha
    for name in jobs:
        path = name+".tsv"
        now,old = table(here/path),table(baseline/path)
        assert len(now)==len(old)==(128 if name=="placement" else 72)
        for a,b in zip(now,old):
            assert all(a[k]==b[k] for k in a if k!="final")
            assert (a["final"]==b["final"])==(a["shape"]=="sphere")
    new,old = table(here/"cuts.tsv"),table(baseline/"cuts.tsv")
    assert len(new)==len(old)==301
    assert Counter(r["layout"] for r in new)=={"43":146,"22":155}
    for a,b in zip(new,old):
        assert list(a.values())[:4]==list(b.values())[:4]
        if b["layout"]=="22":
            assert a==b
        else:
            assert b["layout"]=="8" and a["layout"]=="43" and a["sha"]!=b["sha"]
            assert float(a["carrier"])<float(b["carrier"])
        for k in ("own","own_carrier","old_carrier","back_carrier","self_carrier","cross_carrier"):
            assert float(a[k])==0
    for k,count,limit,larger in [("error",228,5.88e-15,3),("carrier",1,8.89e-16,0),
                                 ("old",16,3.56e-15,5),("back",219,5.88e-15,2),
                                 ("self",4,1.14e-15,0),("cross",24,3.56e-15,4)]:
        values = [float(r[k]) for r in new]
        assert all(0<=v<limit for v in values) and sum(v>0 for v in values)==count
        assert sum(v>float(r[k]) for v,r in zip(values,old))==larger
    print("All 146 planar carrier distances improved, maximum below 8.89e-16 nm")
    print("155 unchanged v22 cuts, 301 exact native and own serial restarts")


def verify(root):
    assert measure(root)==(here/"cuts.tsv").read_bytes()
    for name,n in jobs.items():
        assert digest(root/f"{n}.bcm11/surface_capacity.tsv")==digest(here/(name+".tsv"))
    for n,score in [(317829,682),(317830,591)]:
        log = (root/f"{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit=0"
        assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==score
    for n,m,name,changes in [(831,814,"prefix",16),(835,817,"prefix",16),
                             (834,818,"exchange",12),(833,819,"sequence",32),(833,819,"fresh",0)]:
        log = (root/f"317{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit="+str(int(n==831))
        a,b = [table(root/f"317{j}.bcm11/surface_{name}.tsv") for j in (n,m)]
        assert len(a)==len(b)>0 and sum(x!=y for x,y in zip(a,b))==changes
        for x,y in zip(a,b):
            assert list(x)==list(y)
            for k in x:
                if x[k]!=y[k] and not k.endswith("_sha"):
                    assert k=="versions" and y[k]=="8,8,8,8,41,41,41" and x[k]=="43,43,43,43,41,41,41"
    print("The v43 edits enter a v41 assembly, previous scores and #179 retained")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
