"""Reconcile original refusals, declaration order and byte-exact rate continuations."""
from collections import Counter,defaultdict
import csv
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


old = read(ROOT/"before.tsv")
new = read(ROOT/"after.tsv")
assert len(old)==len(new)==1024
previous = {(x,r["case"],r["step"]):r for x,y in [("9rq","9rs"),("9rw","9ry")]
            for r in read(ROOT.parent/y/"exchange.tsv") if r["step"] in ("1","4")}
assert len(previous)==256
expected = {(s,c,t,o,d) for s,c,t in previous for o in ("cpp","rust") for d in ("0","2")}
stats = defaultdict(Counter)
for a,b in zip(old,new):
    fields = ("stage","case","step","origin","delay")
    key = tuple(b[k] for k in fields)
    expected.remove(key)
    assert all(a[f]==b[f] for f in (*fields,"reads","first_order"))
    s,c,t,o,d = key
    src = previous[s,c,t]
    assert b["reads"]==("1" if o=="rust" else src["read"])
    counts = Counter(rows=1)
    if b["reads"]=="0":
        assert a==b and b["reason"]==src["reason"]
        counts["overlap" if "overlap" in b["reason"] else "ambiguous"]=1
    else:
        assert b["order"]==str(int(b["first_order"]==b["restored_order"]))
        if b["order"]=="0":
            assert d=="2"
            counts["different_after"]=1
        assert all(re.fullmatch("[0-9a-f]{64}",b[k]) for k in
                   ("first_order","final_sha256","rng_sha256"))
        assert b["reason"]=="-" and all(b[k]=="1" for k in
                 ("same_first","same_second","same_end"))
        counts.update(passed=1,history=int(b["histories"])>0,frames=10-int(t)-int(d))
        if a["order"]=="0":
            assert a["restored_order"]!=a["first_order"]
            assert a["histories"]==b["histories"]
            counts["different_before"]+=1
            if a["reason"]!="-":
                counts["rejected"]+=1
            else:
                assert a["same_first"]==a["same_second"]==a["same_end"]=="1"
                assert a["rng_sha256"]==b["rng_sha256"]
        else:
            assert a==b
            counts["unchanged"]+=1
    stats[s,o].update(counts)
    stats["all","all"].update(counts)
assert not expected
all_rows = stats["all","all"]
assert (all_rows["ambiguous"], all_rows["overlap"], all_rows["passed"]) == (96,10,918)
assert all_rows["different_after"]==65
assert (all_rows["different_before"], all_rows["rejected"], all_rows["unchanged"]) == (592,570,326)
fields="rows ambiguous overlap different_before rejected unchanged different_after passed history frames".split()
print("stage","origin",*fields,sep="\t")
for (s,o),c in sorted(stats.items()):
    print(s,o,*(c[k] for k in fields),sep="\t")
