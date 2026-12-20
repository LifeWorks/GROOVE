"""Validate stored cross-engine results. Run from this directory."""
import csv
from collections import Counter, defaultdict
from statistics import median


def table(name):
    with open(name + ".tsv") as data:
        return list(csv.DictReader(data, delimiter="\t"))


rows = table("audit")
assert len({r["file"] for r in rows}) == len(rows) == 96
for field, count in [("check",83),("native",77),("export",73),("import",72)]:
    assert sum(r[field]=="ok" for r in rows) == count
assert Counter(r["version"] for r in rows if r["version"]!="-" and r["export"]!="ok")=={
    "4":2,"19":1,"20":1,"21":1}
previous = table("../ea5cc6e5f4f2/audit")
assert [r["file"] for r in previous]==[r["file"] for r in rows]
changed = {r["file"] for old,r in zip(previous,rows)
           if old["export"]!="ok" and r["export"]=="ok"}
assert len(changed)==26 and changed=={r["path"] for r in table("exchange")}
assert all(new[key]==old[key] for old,new in zip(previous,rows)
           for key in ["mode","version","check","native"])
assert all(r["export"]=="ok" for old,r in zip(previous,rows) if old["export"]=="ok")
assert sum(r["cpp_rng"]=="0" for r in table("before"))==6
assert sum(r["cpp_xyz"]=="0" for r in table("before"))==2
assert table("fixed")==[r for r in table("exchange") if r["version"]!="18"]
assert sum(r["export"]=="ok" for r in table("intermediate"))==72
for r in table("exchange"):
    a=rows[int(r["id"])]
    assert (r["path"],r["version"])==(a["file"],a["version"])
    assert r["export"]==r["read"]=="ok"
    if r["id"]=="37":
        assert a["native"]!="ok" and r["cpp"]=="-"
        continue
    assert a["import"]==r["cpp"]==r["back"]=="ok"
    assert all(r[k]=="1" for k in ["xyz","rng","cpp_rng","cpp_xyz","back_xyz"])
print("New exchanges", sorted(Counter(r["version"] for r in table("exchange")).items()))
for seed in ("1","17","123","832"):
    runs=[r for r in table("contact") if r["seed"]==seed]
    assert {r["mode"] for r in runs}=={"mpi","hybrid","resume"}
    assert len({r["sha256"] for r in runs})==1
    assert all(int(r["decisions"])>0 for r in runs)
assert len(table("contact"))==12
assert {int(r["seed"]) for r in table("coverage")}==set(range(97,129))
assert all(r["end"]=="80000" and r["checkpoints"]=="16" for r in table("coverage"))
for name in ["results","reactive","blocks"]:
    runs=table(name)
    assert len(runs)==15 and len({r["sha256"] for r in runs})==1
    times=defaultdict(dict)
    for row in runs:
        mode=row.get("mode",row.get("version"))
        if name!="blocks":
            assert (int(row["delegated"]),int(row["history"]))==(
                (10062,7930) if mode=="worker" else (0,0))
        times[mode,row["ranks"],row["threads"]][row["rep"]]=float(row["seconds"])
    assert len(times)==5 and all(set(t)=={"1","2","3"} for t in times.values())
    print(name,"median seconds")
    for k,t in sorted(times.items()):
        print(*k, f"{median(t.values()):.2f}")
assert table("results")[0]["sha256"]==table("reactive")[0]["sha256"]
