"""Recompute the saved tables from small stage 9bb observations, no simulation."""
import csv
import gzip
import sys
from collections import Counter, defaultdict
from pathlib import Path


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
    sessions = Counter()
    with gzip.open("observations.tsv.gz","rt") as src:
        for line in src:
            tag, *values = line.split()
            seed,*v = map(int,values)
            if tag in ("site","age"):
                start,d,e = v
                assert d > 0 and e in (0,1) and 1 <= start and start+d <= 80001
                assert (start+d == 80001) == (e == 0)
                spans[tag][d,e] += 1
                sessions[seed,tag,e] += 1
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
    assert exposure == bound and set(live) == set(range(97,129))
    for seed in live:
        assert sum(n*k for (s,n),k in groups.items() if s==seed) == live[seed]
    write("seeds.tsv","seed birth death particle_steps attached_steps lost censored site_loss site_censored",
          [(s,births[s],deaths[s],live[s],bound[s],sessions[s,"age",1],sessions[s,"age",0],
            sessions[s,"site",1],sessions[s,"site",0]) for s in sorted(live)])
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



def pooled():
    # Restrict to independent 80k cohorts with identical rates and timestep.
    counts = Counter()
    for first, directory in [(33, "../16a045d51067"), (65, "../ea5cc6e5f4f2"), (97, ".")]:
        seeds = set()
        with gzip.open(Path(directory)/"observations.tsv.gz","rt") as src:
            for line in src:
                fields=line.split()
                if fields[0] == "age":
                    seed,start,d,e = map(int, fields[1:])
                    assert start > 0 and d > 0 and start+d <= 80001
                    assert e == int(start+d <= 80000)
                    seeds.add(seed)
                    counts[d,e] += 1
        assert seeds == set(range(first,first+32))
    risk = sum(counts.values())
    complete = sum(k for (_,e),k in counts.items() if e)
    print("Whole particles 33-128, completed, censored, exposure",complete,risk-complete,
          sum(d*k for (d,e),k in counts.items()))
    survival = 1.
    out = []
    for d in sorted({d for d,_ in counts}):
        events,censored = counts[d,1], counts[d,0]
        survival *= 1-events/risk
        if events or risk==events+censored:
            out.append((d,risk,events,censored,f"{survival:.8f}"))
        risk -= events+censored
    assert risk==0 and survival>.5
    print("Final pooled whole-particle survival, median unavailable",out[-1])
    write("pooled.tsv","steps at_risk events_at_step censored_at_step survival",out)


def cycles():
    opened = {}
    events = Counter()
    with open("cycles.tsv") as src:
        for line in src:
            seed,step,action,a,i,b,j,x,y = line.split()
            key=(seed,a,i,b,j)
            events[seed,action,x,y] += 1
            if action=="open" and x=="2":
                assert key not in opened and y=="1"
                opened[key]=int(step)
            if action=="reclose":
                assert opened.pop(key)<int(step) and (x,y)==("1","2")
    assert not opened and sum(events.values())==48
    print("Observed topology changes",sorted(events.items()))


followup()
pooled()
cycles()
