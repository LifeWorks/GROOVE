"""Check the fixed-population rigid-body comparisons and supporting PBS runs."""
import csv
import hashlib
from itertools import product
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
solver="632e036da58c672235edcb22fe84933479a0a470"
driver="69d9090970fe07886a3b6d823ba6c5a52dad6945"
reference="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def read(file):
    with file.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def job(root,n,revision,total=0):
    path=root/f"{n}.bcm11"
    log=(path/"job.log").read_text()
    assert log.startswith("Testing "+revision+"\n") and log.endswith("exit=0\n")
    if total:
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed",log,re.M)))==total
    return path


def check():
    path=here/"wide_states.tsv"
    assert digest(path)=="6cf2561339615a826f7b5c7f280d106326bc2548ec1b7f4597c3d407269db820"
    rows=read(path)
    missing=set(product("347","open closed mirror gate hold free slow cat-c cat-q".split(),
                        ["1","17","123","832"]))
    for r in rows:
        missing.remove((r["sites"],r["case"],r["seed"]))
        assert r["result"]=="same"
        assert all(r[k]=="1" for k in ["labels","native","from_cpp","to_cpp"])
        assert all(r[k]=="-" for k in ["counts","xyz","rng"])
        assert re.fullmatch("[01]{11}",r["bonds"])
        assert re.fullmatch("[012]{11}",r["activated"])
        if r["case"] in ("closed","gate"):
            assert "1" not in r["bonds"]
        if r["case"]=="free":
            assert r["activated"]=="0"+"2"*10
    assert not missing
    assert sum("1" in r["bonds"] for r in rows)==45
    assert sum(r["bonds"].count("01") for r in rows)==123
    assert sum(r["bonds"].count("10") for r in rows)==102
    assert sum(r["bonds"][1]=="1" and r["case"]=="free" for r in rows)==6
    assert sum(int(r["activated"][-1])-int(r["activated"][0]) for r in rows)==48
    print("108 cases, 123 associations, 102 releases and 48 spectator switches")
    return rows


def verify(root,rows):
    job(root,317413,solver,632)
    job(root,317414,solver,543)
    for n,name,expected in [(317415,"state_binding","f0aa152e032c8fb2af94e2f3050a378a4e5708dede6a9e86e7d401d69cb830b4"),
                            (317417,"state_release","6590846abc66f93a8b3c82c600a6b75fe8e802b955ab09bb7a77a1033c0c9821"),
                            (317418,"wide_states",digest(here/"wide_states.tsv"))]:
        base=job(root,n,driver if n==317418 else solver)
        assert digest(base/"cpp")==reference
        assert digest(base/(name+".tsv"))==expected
    for r in rows:
        path=base/"-".join(r[k] for k in ("sites","case","seed"))
        assert digest(path/"rs/restart.rsdat")==digest(path/"native/restart.rsdat")==r["restart_sha"]
        for folder in ("DATA","import","back/DATA"):
            assert digest(path/folder/"final_coords.xyz")==digest(path/"rs/final_coords.xyz")
        for step in range(1,11):
            name=f"RESTARTS/rng_state{step}"
            want=(path/"rs"/name).read_bytes()[:4996]
            assert len(want)==4996
            for other in (["."] if step==1 else [".","import","back"]):
                assert (path/other/name).read_bytes()[:4996]==want
    print("Both earlier controls, original RNG sequences, final coordinates and native files verified")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    rows=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows)
