"""Recompute the saved tables from small stage 9aw observations, no simulation."""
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


def natural(path):
    bins = Counter()
    for r in rows(path):
        real, carrier, steps, n, retries = (int(r[k]) for k in
                                          ("real","carrier","substeps","members","retries"))
        length = real + carrier
        assert real > 0 and steps == (10 if length > 30 else 1)
        bins[length,n,retries] += 1
    write("threshold.tsv", "length members retries sweeps",
          [(*k,count) for k,count in sorted(bins.items())])


def contacts(folder):
    boundary = []
    for seed in range(1,17):
        replay = False
        with (Path(folder)/str(seed)/"trace").open() as src:
            for line in src:
                tag,*fields = line.split()
                if tag in ("replay","primary"):
                    replay = tag == "replay"
                elif not replay and tag == "sweep":
                    step,cursor,real,carrier,steps,size = map(int,fields)
                    track = 29 <= real+carrier <= 31
                    if track:
                        boundary.append([seed,step,cursor,real,carrier,steps,size,0])
                elif not replay and tag == "retry" and track:
                    boundary[-1][-1] += 1
    write("boundary.tsv","seed step cursor real carrier substeps members retries",boundary)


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
                assert d > 0 and e in (0,1) and 1 <= start and start+d <= 30001
                assert (start+d == 30001) == (e == 0)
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
    for block in range(3):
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
        for d in sorted({d for d,_ in counts} | {1000,3000,5000,10000,20000,30000}):
            events,censored = counts[d,1],counts[d,0]
            if not risk:
                break
            survival *= 1 - events/risk
            if survival <= .5 and middle is None:
                middle = d
            if d in (1000,3000,5000,10000,20000,30000) or d == middle:
                output.append((tag,d,risk,events,censored,f"{survival:.8f}"))
            risk -= events+censored
        print("Pooled Kaplan-Meier median (steps)", middle)
        assert risk == 0
    write("survival.tsv","unit steps at_risk events_at_step censored_at_step survival",output)


def timing():
    for steps in (48,256):
        runs = defaultdict(dict)
        hashes = set()
        for r in rows(f"results-{steps}.tsv"):
            hashes.add(r["sha256"])
            key = (r["version"],r["ranks"],r["threads"])
            assert r["repeat"] not in runs[key]
            runs[key][r["repeat"]] = float(r["seconds"])
        assert len(hashes) == 1 and len(runs) == 7 + (steps == 256)
        for key,v in sorted(runs.items()):
            assert set(v)=={"1","2","3"} and min(v.values())>0
            print(steps,*key,median(v.values()))


if __name__ == "__main__":
    assert __debug__
    followup()
    timing()
    if len(sys.argv) == 4:
        contacts(sys.argv[3])
        natural(sys.argv[2])
