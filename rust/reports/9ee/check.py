"""Verify whole-body edits, the two reference populations and initial slot order."""
import csv
import hashlib
from itertools import product
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
population="0e4e938a0318f1a1341d8bc2f1a1d1d956b79e41"
solver="cf2d89b064179d1641c773c2bfa3d2c79510e6f5"
driver="84cb4d0eece2d14b47688155d934410492d5540b"
zero="cf3dec73f69fc6c22661a054581c78345216dd10"
refs=["cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4",
      "f5d40dc64f6bc9430cf5dffca04f8f34ad18e71cf5d3b0ce5f54b5e74b8a8eb5"]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(name,digest):
    assert sha(here/name)==digest
    with (here/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def job(root,n,version,total=0):
    path=root/f"{n}.bcm11"
    log=(path/"job.log").read_text()
    assert log.startswith("Testing "+version+"\n") and log.endswith("exit=0\n")
    if total:
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed",log,re.M)))==total
    return path


def check():
    ordinary=read("standard.tsv","4f04ae47790f030e85d3e0ae197bac703d67caae3b83f691b4fc9b25f0c4fa1b")
    diag=read("diagnostic.tsv","cf0126f20b1f4894e96fee82ebe0078e84bca16340a0cb79f9b405fa20f72b10")
    origins=read("origin.tsv","cb3f7ea28ba2c422e9ace04146c90ea944167c789f2dae68192aeacac2857169")
    keys=list(product("347",("birthU","birthP","loss","both"),("1","17","123","832"),("0","1e6")))
    for rows,fresh,expected in [(ordinary,39,[48,42,39,39]),(diag,87,[72,66,96,96])]:
        assert [tuple(r[k] for k in ("sites","mode","seed","rate")) for r in rows]==keys
        assert [sum(int(r[k]) for r in rows) for k in ("births","deaths","active","bonds")]==[854,24,758,159]
        for r in rows:
            assert int(r["final"])==2+int(r["births"])-int(r["deaths"])
            assert r["native1"]==r["native3"]==r["header"]=="1"
            assert (r["from_cpp1"]=="RX1")==(r["mode"]=="both")
            assert (r["from_cpp3"]=="RX1")==(r["mode"]=="both" or (r["mode"],r["seed"])==("loss","832"))
        assert sum(r["counts_diff"]==r["rng_diff"]=="-" and r["xyz"]=="1" for r in rows)==fresh
        assert [sum(r[k]=="1" for r in rows) for k in ["from_cpp1","from_cpp3","to_cpp1","to_cpp3"]]==expected
    assert all(list(a.values())[:10]==list(b.values())[:10] for a,b in zip(ordinary,diag))
    assert all(r["counts_diff"]==r["rng_diff"]=="-" for r in diag)
    assert [r["case"] for r in origins]==["-".join(k) for k in keys if k[1]=="both"]
    for r,model in zip(origins,[r for r in diag if r["mode"]=="both"]):
        assert r["tagged"]==r["plain"]=="1" and r["first_order"]==r["tagged_order"]
        assert (r["first_order"]!="-")==(model["xyz"]=="0")
        if r["first_order"]!="-":
            order=list(map(int,r["serial_permutation"].split(",")))
            assert sorted(order)==list(range(len(order))) and order[0]>0
            assert int(r["first_pose"])==int(r["first_order"])+1
    print("96 cases per control, 854 births, 24 removals and 192 native splits per control")
    print("39 ordinary and 87 diagnostic matches. 24 initial pairs isolate 9 slot permutations")
    return keys


def ids(path):
    rows=(path/"restart.rsdat").read_text().splitlines()
    _,_,n,_,cursor,*_=map(int,rows[1].split())
    return cursor,[int(r.split()[0]) for r in rows[3:3+n]]


def verify(root,keys):
    for i,(revision,tests,functional) in enumerate([(population,633,544),(solver,634,545)]):
        job(root,317420+i*4,revision,tests)
        job(root,317421+i*4,revision,functional)
        base=job(root,317422+i*4,revision)
        assert sha(base/"state_population.tsv")=="8cfba1fdb5978f022c0415f697a7648a08d961a1f7912c948dedfd8359f9b264"
        assert sha(base/"state_exchange.tsv")=="b7d0566ef9a1107a691984010cfa1918dce213508facbc759b5238763734041e"
    assert sha(job(root,317423,population)/"wide_states.tsv")=="6cf2561339615a826f7b5c7f280d106326bc2548ec1b7f4597c3d407269db820"
    corrected=job(root,317427,solver)
    assert sha(corrected/"state_population.tsv")=="c1d6dcac172868ccd1947a7ea184aa16f9561fa8d40a8004df7de3a36d0c4732"
    assert sha(corrected/"state_exchange.tsv")=="117d6582382214bbd360d395cc366f8654c0dfc4b2a38ebb3de6bc215d872db0"
    initial=job(root,317433,zero)
    assert sha(initial/"origin.tsv")==sha(here/"origin.tsv") and sha(initial/"cpp")==refs[1]
    records={}
    for i,name in enumerate(("standard","diagnostic")):
        base=job(root,317428+i,driver)
        assert sha(base/"cpp")==refs[i] and sha(base/"wide_population.tsv")==sha(here/(name+".tsv"))
        for k in keys:
            path=base/"-".join(k)
            target=sha(path/"rs/restart.rsdat")
            assert records.setdefault(k,target)==target
            for step in ("1","3"):
                split=path/step
                assert sha(split/"native/restart.rsdat")==target
                assert ids(split/"reimport")==ids(path/"rs")
                for file in ("copy_numbers_time.dat","final_coords.xyz"):
                    assert sha(split/"native"/file)==sha(split/"reimport"/file)
                for t in range(int(step)+1,11):
                    rng=f"RESTARTS/rng_state{t}"
                    assert sha(split/"reimport"/rng)==sha(path/"rs"/rng)
            if i and k[1]=="both":
                origin=initial/path.name
                saved=(origin/"tagged/restart.dat").read_bytes()
                assert re.sub(rb" RX1 [^\n]+",b"",saved)==(origin/"plain/restart.dat").read_bytes()
                for side,dest in [("plain","DATA"),("tagged","rs")]:
                    assert sha(origin/side/"rng_state")==sha(origin/"start/rng_state")
                    assert sha(origin/side/"DATA/final_coords.xyz")==sha(path/dest/"final_coords.xyz")
    print("Verified both originals, tagged returns and controlled step-zero inputs")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    keys=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),keys)
