"""Verify end-to-end archive and parallel evidence without launching solvers."""
import csv
from collections import Counter, defaultdict
from statistics import median


def rows(name):
    with open(name + ".tsv") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def require_digest(group):
    fingerprints = {row["sha256"] for row in group}
    assert len(fingerprints) == 1 and len(next(iter(fingerprints))) == 64
    return fingerprints.pop()


coverage = rows("coverage")
assert len(coverage) == 960
assert {(int(r["seed"]), int(r["step"])) for r in coverage} == {
    (s,t) for s in range(161,193) for t in range(5000,150001,5000)
}
for row in coverage:
    assert 0 <= int(row["bodies"]) <= int(row["live"]) <= int(row["next_id"])
    assert int(row["sites"]) >= int(row["bodies"])
    for field in ("state_hash", "ages_hash"):
        assert len(row[field]) == 64 and int(row[field],16) >= 0
assert len({r["state_hash"] for r in coverage}) == 960
print("Verified 960 checkpoint summaries for seeds 161-192")
old = rows("before")
assert Counter(r["path"] for r in old if int(r["status"])) == {"original": 15, "back": 9}
cases = rows("late")
assert len(cases) == 108
seen = set()
for r in cases:
    key = r["model"], int(r["seed"]), int(r["split"]), r["path"]
    assert key not in seen
    seen.add(key)
    assert r["status"] == "0" and r["xyz"] == r["rng"] == "1"
    assert 0 <= int(r["changed"]) <= int(r["axes"])
    assert 0 <= float(r["max_nm"]) <= 1e-8
    assert r["ids"] == ("1" if r["version"] == "18" else "-")
    if r["version"] != "18":
        assert (r["split"], r["end"]) == ("32","64")
expected = {(i,s,32,p) for i in ("17","65","66","71","72") for s in (17,123,832)
            for p in ("reload","cpp","back","original")}
expected.update((name,s,t,p) for name,t in [("zero",0),("empty",1),("empty",4),("reuse",6)]
                for s in (1,17,123,832) for p in ("reload","cpp","back"))
assert seen == expected
print("version rows changed_axes largest_delta_nm")
for v in ("4","18","19","20","21"):
    group = [r for r in cases if r["version"]==v]
    print(v,len(group),sum(int(r["changed"]) for r in group),max(float(r["max_nm"]) for r in group))
print("v18 splits by start and end occupancy")
print(sorted(Counter((int(r["live"])>0,int(r["axes"])>0) for r in cases
                     if r["version"]=="18" and r["path"]=="cpp").items()))

for s in (1,17,123,832):
    group = [r for r in rows("contact") if int(r["seed"])==s]
    assert sorted(r["mode"] for r in group) == ["hybrid","mpi","resume"]
    assert all(int(r["decisions"])>0 for r in group)
    require_digest(group)


def key(row):
    return (int(row.get("particles",4097)),row.get("mode",row.get("version")),
            int(row["nodes"]),int(row["ranks"]),int(row["threads"]),int(row["rep"]))


def verify_timing(data, traces, modes, sizes):
    times, calls = {}, {}
    for r in rows(data):
        k = key(r)
        assert k not in times and float(r["seconds"])>0
        times[k] = r
    assert set(times) == {(n,*m,i) for n in sizes for m in modes for i in (1,2,3)}
    for r in rows(traces):
        k,rank = key(r),int(r["rank"])
        assert k in times and k[1]!="serial" and 0<=rank<k[3]
        index = k,rank,r["operation"]
        assert index not in calls and int(r["ns"])>=0
        calls[index] = int(r["ns"])/1e9
        if r["operation"]=="broadcast":
            assert int(r["calls"]) == (512 if k[1]=="blocks" else 0)
        elif r["operation"] in ("scatter","gather") and k[1] in ("writer","worker"):
            assert int(r["calls"]) == (256 if k[1]=="worker" else 128)
    print(data,"particles mode nodes ranks threads wall_s speedup root_MPI_s worker_median_MPI_s")
    for n in sizes:
        group = [r for k,r in times.items() if k[0]==n]
        digest = require_digest(group)
        if data=="population_mpi":
            assert digest==require_digest(rows("../567d38852001/repeat_population"))
        else:
            assert all(r["steps"]=="64" for r in group)
            work = {(int(r["delegated"]),int(r["history"]),int(r["batches"]))
                    for r in group if r["mode"]=="worker"}
            assert len(work)==1
            d,h,b=work.pop()
            assert d>h>b==64
        serial = median(float(r["seconds"]) for r in group if r["ranks"]=="1")
        for m in modes:
            subset = [k for k in times if k[:-1]==(n,*m)]
            wall = median(float(times[k]["seconds"]) for k in subset)
            root,workers=[],[]
            for k in subset:
                if k[1]=="serial":
                    continue
                for rank in range(k[3]):
                    seconds = sum(calls.pop((k,rank,op)) for op in
                                  ("scatter","gather","allgather","alltoall","broadcast"))
                    assert seconds<=float(times[k]["seconds"])+0.02
                    (root if rank==0 else workers).append(seconds)
            print(n,*m,f"{wall:.2f}",f"{serial/wall:.3f}",*(f"{median(t):.4f}" if t else "-" for t in (root,workers)))
    assert not calls


verify_timing("scale","calls",[("serial",1,1,1),("worker",1,4,1),("worker",2,4,1),
              ("worker",2,8,1),("worker",2,4,2),("writer",2,8,1)],(2000,10000,50000,100000))
verify_timing("population_mpi","population_calls",[("serial",1,1,1),("blocks",1,4,1),("blocks",2,4,1),
              ("blocks",2,8,1),("blocks",2,4,2),("new",2,8,1),("new",2,4,2)],(4097,))
