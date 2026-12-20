"""Recheck the mixed bulk/fiber trajectories and serialization evidence."""
from pathlib import Path
import csv
import sys

base = Path(__file__).resolve().parent
pbs = base.parents[2] / "target/pbs"
seeds = (1,17,123,832)
cases = {(kind+"-"+geo,model,s) for kind in "AR"
         for geo in ("axis","normal","diagonal","apart")
         for model in ("model","988.19","release") for s in seeds}


def rows(name,job,src):
    path = base/(name+".tsv")
    if "--local" in sys.argv:
        assert path.read_bytes() == (pbs/f"{job}.bcm11"/(src+".tsv")).read_bytes()
    with path.open() as file:
        return list(csv.DictReader(file, delimiter="\t"))


for table, job, differences in [("before",316171,15), ("mixed",316172,0)]:
    data = rows(table,job,"many")
    assert len(data)==len(cases)
    assert {(r["case"],r["model"],int(r["seed"])) for r in data}==cases
    assert sum(int(r["steps"]) for r in data)==3328
    failed=[]
    for r in data:
        assert int(r["peak"]) in (0,1)
        bad = any(int(r[k]) for k in ("xyz","count","rng"))
        assert r["outcome"]==("different" if bad else "same")
        if bad:
            assert r["case"].startswith("A-")
            failed.append(r)
    assert len(failed)==differences
    print(table,len(data)-differences,"of",len(data),"identical")

data = rows("exchange",316173,"late")
assert len(data)==128
assert {(r["model"],int(r["seed"]),int(r["split"]),r["path"]) for r in data}=={
    ("fiber-bulk-"+kind,s,t,p) for kind in "AR" for s in seeds for t in (1,2,16,32)
    for p in ("reload","cpp","back","original")}
for row in data:
    assert (row["version"],row["end"],row["status"])==("4","64","0")
    assert row["xyz"]==row["rng"]=="1"
    assert int(row["axes"])==12 and int(row["changed"])==0 and float(row["max_nm"])==0.
print("128 serial exchange comparisons matched including all 1536 raw components")

many=rows("many",316181,"late")
assert len(many)==240
assert {(r["model"],int(r["seed"]),int(r["split"]),r["path"]) for r in many}=={
    ("fiber-"+case,s,t,p) for case in ("double","chain","dense") for s in seeds
    for t in (1,2,7,9,32) for p in ("reload","cpp","back","original")}
for r in many:
    assert (r["version"],r["end"],r["status"])==("4","64","0")
    assert int(r["axes"])==(48 if r["model"]=="fiber-dense" else 24)
    assert 0<=float(r["max_nm"])<=1e-12 and r["xyz"]==r["rng"]=="1"
    if "--local" in sys.argv:
        folder=pbs/"316181.bcm11"/("-".join(r[k] for k in ("model","seed","split")))
        got=folder/r["path"]/("RESTARTS/restart64.dat" if r["path"]=="cpp" else "restart.dat")
        def counters(file):
            tail=file.read_bytes().split(b"#counterArrays.NLoops .nCancels")[1]
            return tail.split()
        assert counters(got)==counters(folder/"direct/restart.dat"),folder
print("240 many-point exchanges, max nm",max(float(r["max_nm"]) for r in many))
