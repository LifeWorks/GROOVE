"""Validate the trace summary and the first repartition."""
import csv
from pathlib import Path

with Path(__file__).with_name("traffic.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t"))
cases={"full":(2,32),"first":(2,3),"same":(2,29),"up":(4,29),"down":(1,29),"hybrid":(2,29),"fixed":(4,8),"balanced":(4,8)}
assert [(r["case"],int(r["rank"])) for r in rows]==[(k,i) for k,(n,t) in cases.items() for i in range(n)]
for key,(n,t) in cases.items():
    data=[{k:int(v) for k,v in r.items() if k!="case"} for r in rows if r["case"]==key]
    for r in data:
        assert r["steps"]==t and 0<r["communication_ns"]<=r["step_ns"]
        assert r["messages"]<=r["rounds"]*(n-1)
        assert r["rounds"]==(2*t if t==8 else 4*t+2*r["flags"])
        assert (r["partition_ns"]>0)==(key=="balanced")
    if key=="balanced":
        before=[r["load_before"] for r in data]
        after=[r["load_after"] for r in data]
        assert sum(before)==sum(after)==512 and max(after)<max(before)/2
        print("first repartition",before,after)
print("same, larger, smaller and hybrid restarts, fixed and balanced traffic")
