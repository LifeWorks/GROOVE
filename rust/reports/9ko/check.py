"""Compare held/cycling contacts and recompute compartment transfers by body."""
from collections import Counter, defaultdict
import csv
from itertools import product
import math
from pathlib import Path

reports = Path(__file__).resolve().parents[1]
seeds = (1,17,123,832,7,11,29,83)
tolerance = .000001000001


def rows(stage, key):
    with (reports/stage/(key+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def equal(a, b, tables):
    for key in tables.split():
        name = key+".tsv"
        assert (reports/a/name).read_bytes() == (reports/b/name).read_bytes(), (a,b,name)


def trace():
    equal("9ko/review","9kn/review","trace")
    by_case = defaultdict(list)
    for r in rows("9ko/review","trace"):
        fields = r["fields"].translate(str.maketrans("", "", "[],")).split()
        by_case[r["case"],r["engine"],r["event"]].append(fields)
    cases = {name for name,_,_ in by_case}
    assert len(cases) == 12
    for name in cases:
        def data(engine, event):
            return by_case[name,engine,event]
        retry = name in ("held-17-1.05-enter-3","held-832-1.05-enter-1")
        attempts = 1+int(retry)
        assert len(data("cpp","temporary")) == attempts
        assert len(data("cpp","merged")) == 1
        if retry:
            assert data("cpp","cancel") == [["0","0","1","0"]]
            assert data("rust","trial")[:2] == [["3","1","4","1"],["4","1","3","1"]]
            overlap, = data("rust","overlap")
            assert overlap[:2] == ["4","5"] and float(overlap[2]) < float(overlap[3]) == 7.
        # The reference records only the first step. Ignore later Rust
        # proposals when the free competitor binds on another step.
        for event in ("pose","temporary","merged"):
            reference, actual = data("cpp",event), data("rust",event)
            assert len(actual) >= len(reference)
            for i, (expected, observed) in enumerate(zip(reference,actual)):
                if event == "pose":
                    observed = data("rust","trial")[i]+observed
                assert len(expected) == len(observed) == 10
                assert expected[:4] == observed[:4], (name,event,i)
                assert max(abs(float(x)-float(y)) for x,y in zip(expected[4:],observed[4:])) < 1e-9


def compare(stage):
    equal(stage,"9je","groups group_steps")
    runs, steps, centers = [rows(stage,key) for key in ("wall","wall_steps","wall_centers")]
    assert len(runs) == 192 and len(steps) == 4224 and len(centers) == 25344
    choices = product(seeds, ("held","cycle"), ("1.05","2.0"), ("enter","swap"), (1,3,8))
    total = Counter()
    for i, (seed,case,sep,direction,gap) in enumerate(choices):
        r = runs[i]
        name = f"{case}-{seed}-{sep}-{direction}-{gap}"
        assert r["name"] == name and r["native"] == "1"
        exact = r["count"] == r["xyz"] == r["rng"] == "-"
        assert r["result"] == ("same" if exact else "different")
        physical = all(r["fresh_"+field] == "1" for field in ("counts","types","rng"))
        assert not exact or (physical and float(r["fresh_delta"]) == 0.)
        total.update(runs=1,exact=int(exact),physical=int(physical),native=int(r["native"]),
                     imports=int(r["from_cpp"]),returns=int(r["to_cpp"]))
        if stage == "9ko":
            for path in ("fresh","import","return"):
                assert all(r[path+"_"+k] == "1" for k in ("counts","types","rng"))
                assert 0 <= float(r[path+"_delta"]) <= tolerance
        for offset, engine in enumerate(("rs","DATA")):
            old, previous = "OOOIII", (0,0)
            for t in range(11):
                idx = i*22+offset*11+t
                step = steps[idx]
                assert (step["case"],step["engine"],int(step["step"])) == (name,engine,t)
                assert step["radial"] == "-"
                if stage == "9ko" and engine == "DATA":
                    assert step == dict(steps[idx-11],engine="DATA")
                mask = ""
                body = centers[6*idx:6*idx+6]
                for j, p in enumerate(body):
                    assert (p["case"],p["engine"],int(p["step"]),int(p["id"])) == (name,engine,t,j)
                    mask += {"clat":"O","inr":"I"}[p["kind"]]
                    assert float(p["center_margin"]) >= -tolerance
                    assert math.isfinite(float(p["site_margin"]))
                    assert 0 <= int(p["protruding"]) <= 7
                    if engine == "rs":
                        total["protruding"] += int(p["protruding"])
                assert mask == step["sides"] and (t or old == mask)
                if not t:
                    assert abs(min(float(p["center_margin"]) for p in body[3:])-gap) < .002
                changes = []
                for key,pair in (("enter","OI"),("exit","IO")):
                    changed = "".join(str(k) for k,(a,b) in enumerate(zip(old,mask)) if a+b == pair)
                    assert step[key] == (changed or "-")
                    assert not changed or direction in ("swap",key)
                    changes.append(len(changed))
                links = int(step["outside"]), int(step["inside"])
                if case == "held":
                    assert all(x <= y for x,y in zip(previous,links))
                if engine == "rs":
                    made = any(x < y for x,y in zip(previous,links))
                    total.update(entries=changes[0],exits=changes[1],simultaneous=int(all(changes)),
                                 multi=int(max(changes)>1),cross_and_bind=int(any(changes) and made))
                old,previous = mask,links
    return total


def main():
    if not __debug__:
        raise SystemExit("enable assertions")
    trace()
    equal("9kn","9ko","wall wall_steps wall_centers")
    columns = "runs exact physical native imports returns entries exits simultaneous multi cross_and_bind protruding".split()
    print("stage",*columns,sep="\t")
    for stage, exact in (("9kj",28),("9kk",164),("9kl",184),("9kn",189),("9ko",189)):
        total = compare(stage)
        assert total["exact"] == exact
        if stage == "9ko":
            assert all(total[k] == 192 for k in columns[2:6])
        print(stage,*(total[k] for k in columns),sep="\t")


if __name__ == "__main__":
    main()
