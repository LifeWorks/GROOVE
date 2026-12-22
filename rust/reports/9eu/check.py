"""Validate all capacity histories, the input fixtures and comparisons with prior stages."""
from collections import Counter
from pathlib import Path
import sys

from measure import cases, collect, digest, here, revisions, runs, table

tests = "c348e870436cf6bc10323a1769f49281b5cf1e06"


def check():
    files = (here/"tables.sha256").read_text().splitlines()
    assert len(files)==6
    for line in files:
        sha,name = line.split()
        assert digest(here/name)==sha
    scores = {"small":[15,15,48,54,72,72,0,72],"turnover":[69,72,72,0,72],"placement":[118,120,128,0,128]}
    history = table(here/"history.tsv")
    assert len(history)==18
    expected = []
    for name,ids in runs.items():
        keys = cases(name)
        rows = table(here/f"{name}.tsv")
        assert [tuple(list(r.values())[:4]) for r in rows]==keys
        jobs = [r for r in history if r["grid"]==name]
        assert [int(r["job"]) for r in jobs]==ids
        assert [int(r["exact"]) for r in jobs]==scores[name]
        for r,n in zip(jobs,ids):
            assert r["revision"]==revisions[max(j for j in revisions if j<=n)]
            assert r["exit"]==str(int(int(r["exact"])!=len(keys)))
        assert jobs[-1]["sha"]==jobs[-3]["sha"]==digest(here/f"{name}.tsv")
        if name=="small":
            assert [int(r["rng"]) for r in jobs[:5]]==[45,57,57,63,72]
        totals = [sum(int(r[k]) for r in rows) for k in ("captures","releases","rebindings")]
        assert totals=={"small":[60,3,0],"turnover":[75,58,0],"placement":[26,1,0]}[name]
        for key,r in zip(keys,rows):
            assert r["count"]==r["xyz"]==r["rng"]=="-"
            assert r["original"]==r["free"] and len(bytes.fromhex(r["final"]))==32
            free = list(map(int,r["free"].split(",")))
            assert len(free)==11 and free[0]==int(r["sites"]) and all(0<=x<=free[0] for x in free)
            assert free[0]-free[-1]==int(r["captures"])-int(r["releases"])
            at = min(range(1,10),key=free.__getitem__)
            expected.append((name,"-".join(key),str(at),str(free[at])))
            for i in range(at+1,10):
                if free[i]>free[at]:
                    expected.append((name,"-".join(key),str(i),str(free[i])))
                    break
    cuts = table(here/"cuts.tsv")
    assert len(cuts)==314 and [tuple(list(r.values())[:4]) for r in cuts]==expected
    assert sum(r["free"]=="0" for r in cuts)==49
    assert Counter(r["layout"] for r in cuts)=={"41":311,"42":3}
    for k,count,limit in [("error",236,3.63e-12),("carrier",1,9e-16),("old",80,3.63e-12),
                          ("back",186,5.25e-13),("self",3,3.4e-16),("cross",86,3.63e-12)]:
        errors = [float(r[k]) for r in cuts]
        assert sum(d>0 for d in errors)==count and all(0<=d<limit for d in errors)
    for k in ("own","own_carrier","old_carrier","back_carrier","self_carrier","cross_carrier"):
        assert all(float(r[k])==0 for r in cuts)
    print("272 histories, 161 captures, 62 releases, 49 full surfaces and 42 refill cuts")
    print("314 native cuts and both serial directions agree in all printed frames, maximum distance below 3.63e-12 nm")


def verify(root):
    for name,body in collect(root):
        assert body==(here/(name+".tsv")).read_bytes()
    regression = table(here/"regression.tsv")
    assert len(regression)==18
    for row in regression:
        n,comparison = int(row["job"]),int(row["comparison"])
        d = root/f"{n}.bcm11"
        log = (d/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+(revisions[317741] if n<317750 else tests)
        assert log[-1]=="exit="+row["exit"]
        if comparison<1000:
            assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==comparison
        else:
            file = row["test"]+".tsv"
            assert digest(d/file)==row["sha"]
            old = table(root/f"{comparison}.bcm11"/file)
            now = table(d/file)
            assert len(old)==len(now)>0
            for a,b in zip(old,now):
                assert a.keys()==b.keys()
                for k in a:
                    if a[k]!=b[k]:
                        assert k.endswith("_sha") and n in (317764,317765,317767,317770)
                        assert len(bytes.fromhex(b[k]))==32
    fixture = here.parents[1]/"tests/fixtures/surface_add/scarce"
    for n,labels in [(317754,["box-1-held-17","box-2-held-123","sphere-1-held-123"]),
                     (317752,["box-1-held-24","box-1-held-43","sphere-1-held-7"])]:
        for name in labels:
            d = root/f"{n}.bcm11"/name
            label = name.replace("-held","")
            assert digest(d/"DATA/final_coords.xyz")==digest(fixture/(label+".txt"))
            assert digest(d/"RESTARTS/rng_state10")==digest(fixture/(label+".bin"))
            if n==317754 and name.split("-")[1]=="1":
                stem = name.split("-")[0]
                assert digest(d/"start.txt")==digest(fixture/(stem+".txt"))
                lines = [x.split("#")[0].rstrip() for x in (d/"model.inp").read_text().splitlines()]
                assert (fixture/(stem+".inp")).read_text().splitlines()==[x for x in lines if x]
    source = root/"317758.bcm11/box-1-held-17"
    for path,file in [("RESTARTS/restart2.dat","cpp2.bin"),("cut2/restart.dat","old2.bin"),
                      ("RESTARTS/rng_state2","mt2.bin"),("cut2/rng_state","mt2.bin")]:
        assert digest(source/path)==digest(fixture/file)
    print("Six fixtures, both mobility formats and 18 regression controls verified")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
