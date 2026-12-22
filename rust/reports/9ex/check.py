"""Account for each single-rule result, change of solver and raw archive."""
from collections import Counter
from pathlib import Path
import sys

from measure import base, digest, here, jobs, measure, revision, table


def check():
    files = (here/"tables.sha256").read_text().splitlines()
    assert len(files)==5
    for line in files:
        sha,name = line.split()
        assert digest(here/name)==sha
    history = table(here/"history.tsv")
    assert len(history)==11
    cuts = []
    for name,n in jobs.items():
        rows = table(here/(name+".tsv"))
        keys = base["cases"](name)
        assert [tuple(list(r.values())[:4]) for r in rows]==keys
        sequence = [r for r in history if r["grid"]==name]
        assert int(sequence[-1]["job"])==n and sequence[-1]["revision"]==revision
        assert sequence[-1]["sha"]==digest(here/(name+".tsv"))
        assert [int(r["exact"]) for r in sequence]=={
            "small":[48,54,72,72],"turnover":[51,72,72],"placement":[84,111,120,128]}[name]
        assert [int(r["exit"]) for r in sequence]==[int(int(r["exact"])!=len(rows)) for r in sequence]
        assert [sum(int(r[k]) for r in rows) for k in ("captures","releases","rebindings")]=={
            "small":[54,1,0],"turnover":[65,45,0],"placement":[32,0,0]}[name]
        for r,key in zip(rows,keys):
            assert r["original"]==r["free"] and r["count"]==r["xyz"]==r["rng"]=="-"
            assert len(bytes.fromhex(r["final"]))==32
            free = list(map(int,r["free"].split(",")))
            assert len(free)==11 and free[0]==int(r["sites"]) and all(0<=v<=free[0] for v in free)
            assert free[0]-free[-1]==int(r["captures"])-int(r["releases"])
            first = min(range(1,10),key=free.__getitem__)
            steps = [first]+[i for i in range(first+1,10) if free[i]>free[first]][:1]
            for i in steps:
                cuts.append((name,"-".join(key),str(i),str(free[i]),"8" if key[0]=="box" else "22"))
    rows = table(here/"cuts.tsv")
    assert len(rows)==301 and [tuple(list(r.values())[:5]) for r in rows]==cuts
    assert Counter(r["layout"] for r in rows)=={"8":146,"22":155}
    assert sum(int(r["free"])==0 for r in rows)==58
    for k,n,limit in [("error",266,9.1e-12),("own",120,8.89e-16),("old",148,9.1e-12),
                      ("back",263,8.66e-12),("self",4,1.14e-15),("cross",145,9.1e-12),
                      ("carrier",146,7.375),("back_carrier",14,5.72),("cross_carrier",140,7.375)]:
        values = [float(r[k]) for r in rows]
        assert sum(v>0 for v in values)==n and all(0<=v<limit for v in values)
    for r in rows:
        assert all(float(r[k])==0 for k in ("own_carrier","old_carrier","self_carrier"))
        assert (float(r["carrier"])>0)==(r["layout"]=="8")
    print("272 single-rule runs, 151 captures, 46 releases, 58 full and 29 refill cuts")
    print("301 continuations, 146 v8 carrier replacements retained for #205")


def verify(root):
    assert measure(root)==(here/"cuts.tsv").read_bytes()
    for h in table(here/"history.tsv"):
        run = root/(h["job"]+".bcm11")
        log = (run/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+h["revision"] and log[-1]=="exit="+h["exit"]
        path = run/"surface_capacity.tsv"
        rows = table(path)
        assert digest(path)==h["sha"]
        assert [tuple(list(r.values())[:4]) for r in rows]==base["cases"](h["grid"])
        for k in ("count","xyz","rng"):
            assert sum(r[k]=="-" for r in rows)==int(h[k])
        assert sum(r["count"]==r["xyz"]==r["rng"]=="-" for r in rows)==int(h["exact"])
    samples = here.parents[1]/"tests/fixtures/surface_add/single"
    for shape,seeds in [("box",[17,24,60,56]),("sphere",[7,6,30])]:
        for seed in seeds:
            d = root/f"317811.bcm11/{shape}-1-held-{seed}"
            for source,name in [("DATA/final_coords.xyz",f"{shape}-{seed}.txt"),
                                ("RESTARTS/rng_state10",f"{shape}-{seed}.bin"),
                                ("model.inp",shape+".inp"),("start.txt",shape+".txt")]:
                assert digest(d/source)==digest(samples/name)
    for source,file in [("cut2/restart.rsdat","v8.rsdat"),("RESTARTS/rng_state2","mt2.bin"),
                        ("RESTARTS/restart2.dat","cpp2.bin")]:
        assert digest(root/"317811.bcm11/box-1-held-17"/source)==digest(samples/("box-17-"+file))
    for n,score in [(317812,680),(317813,589)]:
        log = (root/f"{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit=0"
        assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==score
    for n,m,name,changes in [(814,767,"prefix",16),(817,770,"prefix",16),
                             (818,787,"exchange",11),(819,788,"sequence",34),
                             (819,788,"fresh",0),(820,779,"capacity",0)]:
        log = (root/f"317{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit="+str(int(n==814))
        a,b = [table(root/f"317{j}.bcm11/surface_{name}.tsv") for j in (n,m)]
        assert len(a)==len(b)>0 and sum(x!=y for x,y in zip(a,b))==changes
        for x,y in zip(a,b):
            assert list(x)==list(y)
            assert all(x[k]==y[k] or k.endswith("_sha") for k in x)
    print("All 11 comparisons, seven fixed cases, legacy files and regressions verified")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
