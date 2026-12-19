"""Recompute the saved tables from small stage 9ay observations, no simulation."""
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
    losses = Counter()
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
                    if e:
                        losses[seed,start+d,start,d] += 1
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
    with open("loss.tsv") as src:
        records = [line.split() for line in src if line.startswith("lost")]
    assert losses == Counter((int(s),int(t),int(a),int(d)) for _,s,t,_,a,d in records)
    print("Complete lifetimes in steps",sorted(losses.items()))
    assert exposure == bound and set(live) == set(range(17,33))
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
        for d in sorted({d for d,_ in counts} | {2,3,5,1000,3000,5000,10000,20000,30000,40000,50000,60000,70000,80000}):
            events,censored = counts[d,1],counts[d,0]
            if not risk:
                break
            survival *= 1 - events/risk
            if survival <= .5 and middle is None:
                middle = d
            if d in (2,3,5,1000,3000,5000,10000,20000,30000,40000,50000,60000,70000,80000) or d == middle:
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
    assert sum(r["rng_rust_cpp"]=="1" for part in splits.values() for r in part)==15
    assert {(n,r["step"]) for n,part in splits.items() for r in part if r["rust_cpp"]=="0"}=={
        (int(r["split"]),r["step"]) for r in rows("coordinates.tsv")}
    coords=list(rows("coordinates.tsv"))
    assert len(coords)==6 and sum(int(r["changed_rows"]) for r in coords)==7
    assert all(r["label"]=="ap2" and r["counts_match"]=="1" and float(r["max_axis_nm"])<=1e-6 for r in coords)
    assert len(Path("step15-before.tsv").read_text().splitlines())==35
    for n in (29,30,31):
        part=[r for r in rows("boundary.tsv") if int(r["real"])+int(r["carrier"])==n]
        assert all(int(r["steps"])==(10 if n>30 else 1) for r in part)
        print("width",n,"sweeps, retries, trimer as largest mover, largest hit of three",
              len(part),sum(int(r["retries"]) for r in part),
              sum(int(r["largest"])==3 for r in part),sum(int(r["largest_hit"])==3 for r in part))
    print("Odd trimer retries",len(list(rows("odd.tsv"))))
    coverage=list(rows("coverage.tsv"))
    assert [int(r["seed"]) for r in coverage]==list(range(17,33))
    assert all(r["end"]=="80000" and r["checkpoints"]=="16" for r in coverage)
    tx=list(rows("tx1.tsv"))
    assert len(tx)==21 and all(r["result"]=="ok" for r in tx)
    trimer=sum(int(r["count"]) for r in rows("turnover.tsv")
               if r["event"]=="retry" and r["largest"]=="3")
    assert trimer==18508
    print("Retries involving a largest moving partner of three",trimer)
    wall=list(rows("wall.tsv"))
    assert len(wall)==4 and all(int(r["frames"])==501 and float(r["minimum_radius"])>=400 for r in wall)
    before=list(rows("transmit-before.tsv"))
    assert len(before)==8 and all(r["cpp_rc"]=="-11" for r in before)
    assert sum(r["reload_rc"]=="-11" for r in before)==3
    cases=list(rows("transmit.tsv"))
    assert [(r["case"],r["seed"]) for r in cases]==[(r["case"],r["seed"]) for r in before]
    assert Counter(r["product"] for r in cases)=={"interior":4,"exterior":4}
    for r in cases:
        assert r["cpp_rc"]==r["reload_rc"]=="0"
        assert r["cpp_xyz"]==r["cpp_rng"]==r["reload_xyz"]==r["reload_rng"]=="-"
    paired,plane=list(rows("replays.tsv"))[:11],list(rows("replays.tsv"))[11:]
    assert len({r["case"] for r in paired})==11
    assert {r["case"]:(r["first_xyz"],r["first_rng"]) for r in paired
            if int(r["xyz_count"])+int(r["rng_count"])}=={
        "3:17:0:22:9":("1","2"),"3:17:100:52:27":("16","17"),"5:23:0:29:5":("3","4")}
    assert [int(r["case"]) for r in plane]==[10,50,90]
    for r in plane:
        part=splits[int(r["case"])]
        assert r["rng_count"]=="0" and r["first_rng"]=="-"
        assert int(r["xyz_count"])==sum(x["rust_cpp"]=="0" for x in part)
        assert r["first_xyz"]==next((x["step"] for x in part if x["rust_cpp"]=="0"),"-")


def natural():
    models=defaultdict(set)
    counts=Counter()
    with gzip.open("natural.tsv.gz","rt") as src:
        for r in csv.DictReader(src,delimiter="\t"):
            models[r["model"]].add(int(r["seed"]))
            width=int(r["real"])+int(r["carrier"])
            assert int(r["substeps"])==(10 if width>30 else 1)
            assert 1<=int(r["step"])<=100
            counts[width,"sweep"]+=1
            counts[width,"retry"]+=int(r["retries"])
            if r["members"]=="3":
                counts[width,"trimer"]+=1
                counts[width,"trimer_retry"]+=int(r["retries"])
    trials=list(rows("trials.tsv"))
    assert len(models)==len(trials)==8 and all(v<=set(range(1,129)) for v in models.values())
    assert all(r["model"] in models and r["started"]==r["replayed"]=="128" for r in trials)
    print("Trials with at least one sweep",sum(map(len,models.values())))
    for n in (None,29,30,31):
        print("Natural width",n,"sweeps, retries, max mover three and associated retries",
              *(sum(k for (w,t),k in counts.items() if (n is None or n==w) and t==key)
                for key in ("sweep","retry","trimer","trimer_retry")))


if __name__=="__main__":
    assert __debug__
    natural()
    timing()
    followup()
    check()
