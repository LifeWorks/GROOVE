"""Reconstruct transfers by stable body number and compare the two physical traces."""
from collections import Counter
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent


def table(key):
    with (root/(key+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def check():
    control = next(r for r in table("../9ir/comparison") if r["test"] == "concurrent")
    assert control["match"] == "1"
    assert sha256((root/"concurrent.tsv").read_bytes()).hexdigest() == control["expected"]
    assert len(table("concurrent")) == 32
    assert all(r["result"] == "same" and r["native"] == r["from_cpp"] == r["to_cpp"] == "1"
               for r in table("concurrent"))
    rows, history = table("groups"), table("group_steps")
    assert len(rows) == 96 and len(history) == 2112
    groups = {}
    choices = product(("1","17","123","832","7","11","29","83"),("held","cycle"),("1.05","2.0"),
                      ("enter","exit","swap"))
    for i,(seed,case,distance,direction) in enumerate(choices):
        name = "-".join((case,seed,distance,direction))
        r = rows[i]
        assert (r["case"],r["seed"],r["distance"],r["direction"]) == (case,seed,distance,direction)
        assert r["result"] == "same" and r["count"] == r["xyz"] == r["rng"] == "-"
        assert r["native"] == r["from_cpp"] == r["to_cpp"] == "1"
        for path in ("fresh","import","return"):
            assert r[path+"_delta"] == "0" and all(r[path+"_"+k] == "1" for k in ("counts","types","rng"))
        trace = history[22*i:22*i+22]
        totals = groups.setdefault((case,direction),Counter())
        totals["runs"] += 1
        old = "OOOIII"
        previous = [0,0]
        for t,(rs,cpp) in enumerate(zip(trace[:11],trace[11:])):
            assert rs["engine"] == "rs" and cpp["engine"] == "DATA"
            assert dict(rs,engine="DATA") == cpp
            assert rs["case"] == name and int(rs["step"]) == t and rs["radial"] == "-"
            mask = rs["sides"]
            assert len(mask) == 6 and set(mask) <= set("OI")
            assert t or mask == old
            changes = []
            for key,pair in (("enter","OI"),("exit","IO")):
                members = "".join(str(j) for j,(a,b) in enumerate(zip(old,mask)) if a+b == pair)
                assert (members or "-") == rs[key]
                assert not members or direction in (key,"swap")
                changes.append(len(members))
            incoming,outgoing = changes
            links = [int(rs[k]) for k in ("outside","inside")]
            assert all(v >= 0 for v in links)
            if case == "held":
                assert all(a <= b for a,b in zip(previous,links))
            totals.update(entries=incoming, exits=outgoing, multi=int(max(changes)>1),
                          simultaneous=int(min(changes)>0), with_bond=int(any(changes) and any(links)),
                          new_bond=int(any(changes) and any(a < b for a,b in zip(previous,links))))
            old, previous = mask,links
    keys = "runs entries exits multi simultaneous with_bond new_bond".split()
    print("case","direction",*keys,sep="\t")
    for (case,direction),values in groups.items():
        assert values["runs"] == 16
        print(case,direction,*(values[k] for k in keys),sep="\t")
    assert all(sum(x[k] for x in groups.values()) > 0 for k in keys)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
