"""Check immutable trajectory/exchange results. --local also reads PBS counters."""
import csv
import sys
from collections import Counter
from pathlib import Path

here = Path(__file__).resolve().parent
fixtures = here.parents[1] / "tests/fixtures/fiber"
pbs = here.parents[2] / "target/pbs"
horizons = {"model":20,"25":20,"988.19":20,"area":64,"release":64}
seeds = (1,17,123,832)


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def counters(path):
    data = path.read_bytes().split(b"#counterArrays.NLoops .nCancels")[1]
    a,b = data.split(b"#counterArrays.bindPairList")
    return tuple(map(int,a.split())),tuple(map(int,b.split()))


trace = rows(fixtures/"trajectory.tsv")
assert len(trace)==752
states = {}
contacts = 0
bound = Counter()
for r in trace:
    name = "model" if r["rate"]=="1" else r["rate"]
    key = name,int(r["seed"])
    n = int(r["step"])
    assert key[1] in seeds and n<=horizons[name]
    previous = states.get(key,(0,0))
    assert n == previous[0]+1
    assert r["bound"] in ("0","1")
    bound[int(r["bound"])-previous[1]] += 1
    states[key] = n,int(r["bound"])
    contacts += r["ka"]!="-"
assert len(states)==20 and contacts==407 and bound[1]==80 and bound[-1]==75
print("trajectories steps encounters joins breaks",len(states),len(trace),contacts,bound[1],bound[-1])
expected = {("fiber-"+name,s,t,path)
            for name,end in horizons.items() for s in seeds for t in (1,end//2)
            for path in ("reload","cpp","back","original")}
for table in ("before","exchange"):
    seen = set()
    changed,largest=0,0
    for row in rows(here/(table+".tsv")):
        i,s,t,p = row["model"],int(row["seed"]),int(row["split"]),row["path"]
        key = (i,s,t,p)
        assert key not in seen
        seen.add(key)
        end = horizons[i[6:]]
        assert row["version"]=="4" and int(row["end"])==end
        if table=="before" and p in ("back","original"):
            assert row["status"]=="1"
            continue
        assert row["status"]=="0" and row["xyz"]==row["rng"]=="1"
        assert int(row["axes"])==12 and 0<=float(row["max_nm"])<=1e-12
        changed+=int(row["changed"])
        largest=max(largest,float(row["max_nm"]))
        if "--local" in sys.argv and table=="exchange":
            root = pbs/"316154.bcm11"/f"{i}-{s}-{t}"
            got = root/p/("RESTARTS/restart%d.dat"%end if p=="cpp" else "restart.dat")
            assert counters(got)==counters(root/"direct/restart.dat"),key
    assert seen==expected
    print(table,len(seen),"rows, changed axes and maximum nm among successful rows",changed,largest)
if "--local" in sys.argv:
    for job,table in [(316152,"before"),(316154,"exchange")]:
        assert (pbs/f"{job}.bcm11/late.tsv").read_bytes()==(here/(table+".tsv")).read_bytes()
    for job,table in [(316143,"original"),(316146,"kernel")]:
        assert (pbs/f"{job}.bcm11/kernel.tsv").read_bytes()==(fixtures/(table+".tsv")).read_bytes()

many_keys = {(c,m,s) for c in ("double","triple","mirror","chain","dense")
             for m in ("model","988.19","release") for s in seeds}
last_two = {("dense",17):10,("dense",123):8}
original = {("chain",1):2,("dense",1):2,("dense",17):10,("dense",123):2}
for job,name,bad in [(316158,"many_before",original),(316160,"many_shift",last_two),
                     (316161,"many_legacy",last_two),(316163,"many",{})]:
    table = here/(name+".tsv")
    data = rows(table)
    assert len(data)==60
    assert {(r["case"],r["model"],int(r["seed"])) for r in data}==many_keys
    assert sum(int(r["steps"]) for r in data)==2080
    for row in data:
        expected = bad.get((row["case"], int(row["seed"])),0) if row["model"]=="release" else 0
        assert row["outcome"]==("different" if expected else "same")
        assert int(row["count"])==expected
        assert int(row["rng"])==(expected+1 if expected else 0)
        assert int(row["xyz"])==(3 if expected and row["case"]=="chain" else expected)
    if "--local" in sys.argv:
        assert (pbs/f"{job}.bcm11/many.tsv").read_bytes()==table.read_bytes()
    print(name,"matched",len(data)-len(bad),"of",len(data))
