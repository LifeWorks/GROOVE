"""Recompute the saved tables from small stage 9ax observations, no simulation."""
import csv
import gzip
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median


def rows(path):
    with open(path) as src:
        yield from csv.DictReader(src, delimiter="\t")


def write(name, header, data):
    with open(Path(sys.argv[1])/name, "w") as out:
        print(*header.split(), sep="\t", file=out)
        for row in data:
            print(*row, sep="\t", file=out)


def followup():
    spans = defaultdict(Counter)
    groups = Counter()
    population = Counter()
    live, bound, exposure, eligible, births, deaths = [Counter() for _ in range(6)]
    with gzip.open("observations.tsv.gz","rt") as src:
        for line in src:
            tag, *values = line.split()
            seed,*v = map(int,values)
            if tag in ("site","age"):
                start,d,e = v
                assert d > 0 and e in (0,1) and 1 <= start and start+d <= 80001
                assert (start+d == 80001) == (e == 0)
                spans[tag][d,e] += 1
                if tag == "age":
                    exposure[seed] += d
            elif tag == "population":
                block,n,b,k = v
                assert 0 <= b <= n
                population[block,n,b] += k
                live[seed] += n*k
                bound[seed] += b*k
            elif tag == "group":
                n,k = v
                groups[seed,n] += k
            elif tag == "edit":
                n,b,d,k = v
                assert d <= n
                eligible[seed] += n*k
                births[seed] += b*k
                deaths[seed] += d*k
            else:
                raise ValueError(tag)
    assert exposure == bound and set(live) == set(range(1,17))
    for seed in live:
        assert sum(n*k for (s,n),k in groups.items() if s==seed) == live[seed]
    print("Eligible, births, deaths", *(sum(c.values()) for c in (eligible,births,deaths)))
    print("Group steps", sorted(Counter({size:sum(k for (_,n),k in groups.items() if n==size)
                                         for size in {n for _,n in groups}}).items()))
    write("population.tsv","block live attached steps", [(*key,k) for key,k in sorted(population.items())])
    for block in range(8):
        counts = Counter()
        attached = 0
        for (j,n,b),k in population.items():
            if j == block:
                counts[n] += k
                attached += b*k
        total = sum(counts.values())
        assert total == 160000
        def quantile(p):
            seen = 0
            for n,k in sorted(counts.items()):
                seen += k
                if seen >= total*p:
                    return n
        print(block, "mean live and attached", round(sum(n*k for n,k in counts.items())/total,3),
              round(attached/total,3), "live p05 p50 p95 max", *(quantile(p) for p in (.05,.5,.95,1)))
    output = []
    for tag,counts in sorted(spans.items()):
        complete = sum(k for (_,e),k in counts.items() if e)
        risk = sum(counts.values())
        survival = 1.
        middle = None
        print(tag,"events censored",complete,risk-complete)
        for d in sorted({d for d,_ in counts} | {3,1000,3000,5000,10000,20000,30000,40000,50000,60000,70000,80000}):
            events,censored = counts[d,1],counts[d,0]
            if not risk:
                break
            survival *= 1 - events/risk
            if survival <= .5 and middle is None:
                middle = d
            if d in (3,1000,3000,5000,10000,20000,30000,40000,50000,60000,70000,80000) or d == middle:
                output.append((tag,d,risk,events,censored,f"{survival:.8f}"))
            risk -= events+censored
        print("Pooled Kaplan-Meier median (steps)", middle)
        assert risk == 0
    write("survival.tsv","unit steps at_risk events_at_step censored_at_step survival",output)


def timing():
    runs = defaultdict(dict)
    hashes = set()
    for r in rows("results.tsv"):
        hashes.add(r["sha256"])
        key = (r["version"],r["nodes"],r["ranks"],r["threads"])
        assert r["rep"] not in runs[key]
        runs[key][r["rep"]] = float(r["seconds"])
    assert len(hashes) == 1 and len(runs) == 9
    for key,v in sorted(runs.items()):
        assert set(v)=={"1","2","3"} and min(v.values())>0
        print("median",*key,median(v.values()))


def check():
    splits = defaultdict(list)
    for r in rows("audit.tsv"):
        splits[int(r["split"])].append(r)
    assert set(splits)=={10,50,90}
    for n,part in sorted(splits.items()):
        assert [int(r["step"]) for r in part]==list(range(n+1,101))
        for r in part:
            assert r["cpp_stock"]=="1" and r["rng_cpp_stock"]!="0"
            assert r["rust_cpp"]==r["rust_stock"] and r["rng_rust_cpp"]==r["rng_rust_stock"]
        print("split",n,"different frames and random states",
              sum(r["rust_cpp"]=="0" for r in part),sum(r["rng_rust_cpp"]=="0" for r in part))
    for n in (29,30,31):
        part=[r for r in rows("boundary.tsv") if int(r["real"])+int(r["carrier"])==n]
        assert all(int(r["steps"])==(10 if n>30 else 1) for r in part)
        print("width",n,"sweeps, retries, trimer as largest mover, largest hit of three",
              len(part),sum(int(r["retries"]) for r in part),
              sum(int(r["largest"])==3 for r in part),sum(int(r["largest_hit"])==3 for r in part))
    trials=Counter()
    keep=Counter()
    with open("scan.tsv") as src:
        for line in src:
            seed,block,tag,t,a,b=line.split()
            assert int(block)<int(t)<=int(block)+5000
            if tag=="sum":
                trials[29]+=int(a)
                trials[31]+=int(b)
                trials["targets"]+=1
            else:
                assert tag=="hit" and 0<int(a)<1024
                keep[int(b)]+=1
    assert trials=={29:26,31:30,"targets":56} and keep=={29:5,31:6}
    with open("loss.tsv") as src:
        events=[line.split() for line in src if line.startswith("lost")]
    assert [(int(row[3]),int(row[2])-int(row[4])) for row in events]==[(7022,3),(12610,3)]
    for r in rows("plane.tsv"):
        n=int(r["split"])
        part=splits[n]
        assert len(part)+1==int(r["frames"])
        for col,field in [("rust_stock","first_xyz_diff"),("rng_rust_stock","first_rng_diff"),
                          ("cpp_stock","stock_reload_diff")]:
            assert next((x["step"] for x in part if x[col]=="0"),"-")==r[field]
    original=[r for r in rows("paired.tsv") if r["first_xyz_diff"]!="-"]
    first=list(rows("first.tsv"))
    assert len(original)==len(first)==6
    for r in first:
        n,g,k,seed,target=r["case"].split(":")
        assert any((f"n{n}-d{g}-k{k}",seed,target,r["step"])==
                   (f["case"],f["seed"],f["target"],f["first_xyz_diff"]) for f in original)
    for r in rows("wall.tsv"):
        assert int(r["frames"])==501 and float(r["minimum_radius"])>=400
    assert len(list(rows("tx1.tsv")))==21


if __name__ == "__main__":
    assert __debug__
    followup()
    timing()
    check()
