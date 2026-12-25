"""Verify both repetitions including every original field."""
from collections import Counter
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


print("solver","rows","refused","order_changed","exact","delayed_differences",sep="\t")
for name in ("before","after"):
    old = read(ROOT.parent/"9sc"/(name+".tsv"))
    new = read(ROOT/(name+".tsv"))
    assert len(old)==len(new)==1024
    counts = Counter()
    for a,r in zip(old,new):
        assert all(r[key]==value for key,value in a.items())
        outcome = tuple(r[k] for k in ("first_templates","second_templates","restored_rules"))
        if r["reads"]=="0":
            assert outcome==("-","-","-")
            counts["refused"]+=1
        elif outcome==("0","1","0"):
            assert name=="before" and r["order"]=="0" and r["reason"]!="-"
            assert r["same_first"]==r["same_second"]==r["same_end"]=="-"
            counts["order_changed"]+=1
        else:
            assert outcome==("1","1","1") and r["reason"]=="-"
            assert r["same_first"]==r["same_second"]==r["same_end"]=="1"
            counts["exact"]+=1
            if r["order"]=="0":
                assert r["delay"]=="2"
                counts["delayed"]+=1
    assert counts["refused"]==106
    assert (counts["order_changed"],counts["exact"],counts["delayed"])==(
        (570,348,22) if name=="before" else (0,918,65))
    print(name,len(old),*(counts[k] for k in ("refused","order_changed","exact","delayed")),sep="\t")
