"""Recompute the saved tables from small stage 9az observations, no simulation."""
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
    assert exposure == bound and set(live) == set(range(33,65))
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
        assert total == 320000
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
            if (tag=="age" and events) or d in (2,3,5,1000,3000,5000,10000,20000,30000,40000,50000,60000,70000,80000) or d == middle:
                output.append((tag,d,risk,events,censored,f"{survival:.8f}"))
            risk -= events+censored
        print("Pooled Kaplan-Meier median (steps)", middle)
        assert risk == 0
    write("survival.tsv","unit steps at_risk events_at_step censored_at_step survival",output)



def checks():
    with open("guard.tsv") as src:
        guard=[s.split() for s in src.readlines()[1:]]
    historical=list(rows("replays.tsv"))
    assert len(guard)==11 and len(historical)==14
    for (case,end,rejected,*first),old in zip(guard,historical):
        assert [case,end,rejected]==[old["case"],old["end"],old["first_xyz"]]
        assert first==["-"]*3
    assert sum(r[2]!="-" for r in guard)==3
    for r in historical[-3:]:
        assert r["xyz_count"]==r["rng_count"]=="0"
    audit=list(rows("audit.tsv"))
    assert [(int(r["split"]),int(r["step"])) for r in audit]==[
        (t,i) for t in (10,50,90) for i in range(t+1,101)]
    for r in audit:
        assert r["rust_stock"]==r["cpp_stock"]==r["rust_cpp"]=="1"
        assert r["rng_rust_stock"]==r["rng_cpp_stock"]==r["rng_rust_cpp"]==(
            "1" if int(r["step"])%10==0 else "-")
    assert not list(rows("coordinates.tsv"))
    def space(name):
        with open(name) as src:
            return [line.split() for line in src.readlines()[1:]]
    assert not space("difference.tsv")
    changes=space("difference-before.tsv")
    assert len(changes)==7 and len({(a,b) for a,b,*_ in changes})==6
    for name in ("precision-before.tsv","precision.tsv"):
        values=space(name)
        assert len(values)==140
        peak=max(float(r[3]) for r in values)
        assert peak<1e-9
        print(name,"max error nm",peak,"axes differing",sum(int(r[2]) for r in values))
    for n in (29,30,31):
        part=[r for r in rows("boundary.tsv") if int(r["real"])+int(r["carrier"])==n]
        assert all(int(r["steps"])==(10 if n>30 else 1) for r in part)
        print("width",n,"sweeps, retries, max mover three",len(part),
              sum(int(r["retries"]) for r in part),sum(r["largest"]=="3" for r in part))
    print("Trimer retries",sum(int(r["count"]) for r in rows("turnover.tsv")
            if r["event"]=="retry" and r["largest"]=="3"))
    print("Odd trimer retries",len(list(rows("odd.tsv"))))
    coverage=list(rows("coverage.tsv"))
    assert [int(r["seed"]) for r in coverage]==list(range(33,65))
    assert all(r["end"]=="80000" and r["checkpoints"]=="16" for r in coverage)
    assert sum(int(r["final_attached"]) for r in coverage)==sum(1 for l in
        gzip.open("observations.tsv.gz","rt") if l.startswith("age") and l.split()[-1]=="0")
    assert len(list(rows("transmit.tsv")))==8
    for r in rows("transmit.tsv"):
        assert r["cpp_rc"]==r["reload_rc"]=="0"
        assert r["cpp_xyz"]==r["cpp_rng"]==r["reload_xyz"]==r["reload_rng"]=="-"
    assert len(list(rows("tx1.tsv")))==21 and all(r["result"]=="ok" for r in rows("tx1.tsv"))
    assert len(list(rows("wall.tsv")))==4 and all(r["frames"]=="501" and
        float(r["minimum_radius"])>=400 for r in rows("wall.tsv"))
    cases=space("multi.tsv")
    old=space("multi-before.tsv")
    assert [r[:4] for r in cases]==[r[:4] for r in old]
    assert len(cases)==8 and len({(r[0],r[2],r[3]) for r in cases})==8
    assert sum(r[6]=="2" for r in old)==4
    for r in cases:
        assert r[5:]==["-"]*4 and float(r[4])<1e-10
    print("TX1 max native coordinate delta nm",max(float(r[4]) for r in cases))


if __name__=="__main__":
    assert __debug__
    followup()
    checks()
