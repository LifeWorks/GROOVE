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
