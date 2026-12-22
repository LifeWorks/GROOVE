"""Check the independent ring evidence, optionally including the full PBS files."""
from hashlib import sha256
from math import acos, dist, hypot, sqrt
from pathlib import Path
import sys

from measure import here, jobs, key, measure, outputs, poses, read_table


def load():
    for line in (here/"tables.sha256").read_text().splitlines():
        digest,name = line.split()
        assert sha256((here/name).read_bytes()).hexdigest()==digest,name
    initial,pilot,directed,unique,rotations,depleted,chord = (
        read_table(here/(name+".tsv")) for name in
        ("initial","pilot","directed","unique","rotations","depleted","chord"))
    assert [len(v) for v in (initial,pilot,directed,unique,rotations,depleted,chord)]==[20,210,51,31,51,24,24]
    assert [key(r) for r in initial+unique]==[key(r) for r in directed]==[key(r) for r in rotations]
    assert [sum(int(r[k])>0 for r in pilot) for k in ("falls","fallback")]==[66,11]
    assert [sum(int(r[k]) for r in pilot) for k in ("falls","fallback")]==[495,24]
    a,b,c = [{key(r):r for r in v} for v in (directed,unique,rotations)]
    sixteen = "equator-16-1.35-61-3800"
    twenty = "equator-20-2.4-99-3800"
    assert [a[sixteen][k] for k in ("visits","steps","falls","rng")]==["32","5","17","3"]
    assert [b[sixteen][k] for k in ("visits","steps","falls","rng")]==["16","1","9","-"]
    assert [v[twenty]["rng"] for v in (a,b,c)]==["2","2","-"]
    assert [v[twenty]["count"] for v in (a,b,c)]==["5","3","-"]
    assert [(v["region"],v["n"],v["seed"]) for v in depleted if v["count"]=="1"]==[
        ("equator","29","61"),("equator","32","61"),("pole","32","61")]
    assert [v["rng"] for v in chord if v["rng"]!="-"]==["8","6"]
    geometry = read_table(here/"geometry.tsv")
    assert len(geometry)==75 and sum(float(r["stock_radius"])>70+1e-8 for r in geometry)==74
    assert [float(r["second"]) for r in geometry if float(r["first"])>=1>float(r["second"])]==[0.1839072434112862]
    assert sum(float(r["first"])<1 for r in geometry)==19
    assert sum(r["import_delta"]!="-" for r in geometry)==56
    assert all(float(r["import_delta"])<7.4e-8 for r in geometry if r["import_delta"]!="-")
    expected = {"threshold":(24,23,0,15,10,127),"rings":(31,31,1,21,24,157)}
    tables = {}
    for _,_,name in jobs:
        stock,diagnostic = [read_table(here/(name+suffix+".tsv")) for suffix in ("","-reflected")]
        tables[name] = stock
        rows = [r for r in geometry if r["set"]==name]
        assert [r["case"] for r in rows]==[key(r) for r in stock]==[key(r) for r in diagnostic]
        assert len(set(key(r) for r in stock))==len(stock)
        good = [r for r in diagnostic if r["rng"]=="-"]
        assert (sum(r["count"]=="-" for r in stock),sum(r["rng"]=="-" for r in stock),
                sum(r["xyz"]=="-" for r in stock),sum(r["xyz"]=="-" for r in diagnostic),
                sum(int(r["falls"])>0 for r in good),sum(int(r["falls"]) for r in good))==expected[name]
        for r,s,t in zip(rows,stock,diagnostic):
            assert list(s.values())[:15]==list(t.values())[:15]
            assert min(float(r[k]) for k in ("serial_min","physical_min"))>1
            assert max(float(r[k]) for k in ("serial_radius","physical_radius","reflected_radius"))<=70+1e-8
            if float(r["stock_min"])<1:
                step = "1" if float(r["first"])<1 else "2"
                assert s["count"]==t["count"]==s["xyz"]==t["xyz"]==step
                assert s["rng"]==t["rng"]=="2"
            else:
                assert t["rng"]==s["count"]==t["count"]=="-" and t["cpp"]==t["falls"]
                assert s["rng"]==("8" if key(s)=="equator-31-3.4-123-3800" else "-")
                assert float(r["reflected_delta"])<7.4e-8
    assert [key(r) for r in chord]==[key(r) for r in tables["threshold"]]
    assert [key(r) for r in rotations]==[key(r) for r in tables["rings"]]
    return tables


def replay(root,tables):
    assert measure(root)==(here/"geometry.tsv").read_bytes()
    for k,(j,_,name) in enumerate(jobs):
        production = root/f"{317645+k}.bcm11"
        log = (production/"job.log").read_text().splitlines()
        assert log[0]=="Testing 3888297bcbeb0abdd7ff74af729a210ee648e602" and log[-1]=="exit=1"
        plain = read_table(production/"surface_cluster.tsv")
        assert len(plain)==len(tables[name])
        for a,b in zip(tables[name],plain):
            assert key(a)==key(b) and all(a[f]==b[f] for f in ("serial","physical","cpp","count","xyz","rng"))
            traced = root/f"{j}.bcm11"/key(a)
            fresh = production/key(a)
            n = int(a["n"])
            assert outputs(traced,n,foreign=True)==outputs(fresh,n,foreign=True)
            for policy in ("serial","physical"):
                assert outputs(traced/policy,n)==outputs(fresh/policy,n)
                assert (traced/policy/"restart.rsdat").read_bytes()==(fresh/policy/"restart.rsdat").read_bytes()
    for j,want in ((317626,432),(317634,624)):
        d = root/f"{j}.bcm11/pole-32-3.4-61-3800"
        coords = poses(d,5,32)
        a,b = coords[1],coords[3*28+1]
        cutoff = 1+7*sqrt(5.66*0.1)
        x,y = hypot(*a),hypot(*b)
        arc = (x+y)*0.5*acos(sum(p*q for p,q in zip(a,b))/x/y)
        assert dist(a,b)<cutoff<arc
        for folder,cursor in [(d,624),(d/"serial",want)]:
            state = (folder/"RESTARTS/rng_state6").read_bytes()
            assert int.from_bytes(state[4992:4996],"little")==cursor
    print("75 uninstrumented traces, 600 native and 600 serial suffixes, 112 imports and returns")


if __name__=="__main__":
    tables = load()
    if len(sys.argv)>1:
        replay(Path(sys.argv[1]),tables)
    print("75 rings, 55 reference traces meeting exclusion, 34 natural fallbacks, 284 calls")
