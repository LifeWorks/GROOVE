"""Recompute the saved tables from small stage 9ba observations, no simulation."""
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
    assert exposure == bound and set(live) == set(range(65,97))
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



def dense(name,first,steps):
    bins = Counter()
    lengths = Counter()
    done = set()
    witnesses = set()
    with open(name) as data:
        for line in data:
            tag, *fields = line.split()
            seed,*args = map(int,fields)
            if tag == "end":
                assert args[0] == steps and seed not in done
                done.add(seed)
            elif tag == "hit":
                t, b, d, flags, loops, opened = args
                assert 0 < t <= steps
                witnesses.add((seed,t,b,d,flags,loops,opened))
            else:
                assert tag == "bin"
                birth, death, flags, loops, opened, count = args
                assert 0 <= flags < 32 and count > 0
                lengths[seed] += count
                if flags & 1:
                    bins["rollback"] += count
                    if birth and death:
                        bins["rollback_birth_death"] += count
                        if flags & 14:
                            bins["rollback_birth_death_trimer"] += count
                if flags & 2:
                    bins["width29"] += count
                if flags & 4:
                    bins["width31"] += count
                if loops >= 2:
                    bins["multiple_cycles"] += count
                if opened:
                    assert loops >= 2
                    bins["lost_cycle_edge"] += count
    assert done == set(range(first,first+16)) == set(lengths)
    assert set(lengths.values()) == {steps}
    if first == 201:
        assert (207,9296,1,1,9,0,0) in witnesses
    else:
        assert (253,17943,1,3,0,2,1) in witnesses
    print(name, "updates", sum(lengths.values()), "saved",len(witnesses), sorted(bins.items()))


def audit():
    records=list(rows("audit.tsv"))
    assert len({r["file"] for r in records})==len(records)==96
    assert not any("mismatch" in field for r in records for field in r.values())
    for k in ("check","native","export","import"):
        print(k, sum(r[k]=="ok" for r in records))
    for version in range(1,24):
        subset=[r for r in records if r["version"]==str(version)]
        if subset:
            print("v",version,"writes/native/export/read",len(subset),
                  *(sum(r[k]=="ok" for r in subset) for k in ("native","export","import")))
    assert len(list(rows("coverage.tsv")))==32
    assert set((r["seed"],r["checkpoints"]) for r in rows("coverage.tsv"))=={
        (str(i),"16") for i in range(65,97)}
    scans=list(rows("boundary.tsv"))
    for width in (29,30,31):
        sub=[r for r in scans if int(r["real"])+int(r["carrier"])==width]
        assert all(int(r["steps"])==(10 if width>30 else 1) for r in sub)
        print("width/sweeps/retries",width,len(sub),sum(int(r["retries"]) for r in sub))
    retry=Counter((int(r["seed"]),int(r["step"])) for r in rows("odd.tsv"))
    assert retry=={(70,69817):1,(78,70743):1,(87,52558):2}
    print("odd trimer retries",sorted(retry.items()))
    print("largest mover three",sum(int(r["count"]) for r in rows("turnover.tsv")
            if r["event"]=="retry" and r["largest"]=="3"))
    contacts=list(rows("contact.tsv"))
    assert len(contacts)==12
    for seed in (1,17,123,832):
        part=[r for r in contacts if int(r["seed"])==seed]
        assert {r["mode"] for r in part}=={"mpi","hybrid","resume"}
        assert len({r["sha256"] for r in part})==1
        assert all(int(r["decisions"])>0 for r in part)
    print("isolated decisions in 12 runs",sum(int(r["decisions"]) for r in contacts))


def plane(name):
    with open(name) as f:
        data=list(csv.DictReader(f,delimiter=" "))
    for seed in (123,321,989):
        part=[r for r in data if int(r["seed"])==seed]
        assert [int(r["step"]) for r in part]==list(range(20,201))
        assert [int(r["step"]) for r in part if r["rng"]!="-"]==list(range(40,201,20))
        assert all(abs(abs(float(r["cpp"])-float(r["rust"]))-float(r["max_nm"]))<1e-18 for r in part)
        changed=[int(r["step"]) for r in part if int(r["printed_rows"])]
        bad=[int(r["step"]) for r in part if r["rng"]=="0"]
        if name in ("projected.tsv", "precision.tsv"):
            assert not changed and not bad
            assert max(float(r["max_nm"]) for r in part) < 1e-11
        print(name,seed,"different frames",len(changed),"first",changed[:1],
              "different RNG",len(bad),"first",bad[:1],
              "peak",max(float(r["max_nm"]) for r in part),
              "different axes",sum(int(r["different"]) for r in part))


if __name__=="__main__":
    assert __debug__
    followup()
    dense("dense.txt",201,30000)
    dense("growth.txt",241,22000)
    audit()
    plane("baseline.tsv")
    plane("guarded.tsv")
    plane("projected.tsv")
    plane("precision.tsv")
    with open("imports.tsv") as f:
        imports = list(csv.DictReader(f, delimiter=" "))
    assert [(int(r["seed"]), int(r["step"])) for r in imports] == [
        (s, t) for s in (123, 321, 989) for t in range(20, 181, 20)]
    assert all((r["error"],r["current"],r["next"]) == ("0","1","1") for r in imports)
    for col in ("current_nm","next_nm"):
        peak = max(float(row[col]) for row in imports)
        assert peak < 1e-11
        print("27 imports", col, peak)
