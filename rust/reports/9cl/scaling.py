"""Validate placement, compute per-repetition timings and apply the protocol."""
import csv
import sys
from itertools import product
from pathlib import Path
from statistics import median

path=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name("timings.tsv")
with path.open() as f:
    data=list(csv.DictReader(f,delimiter="\t"))
assert len(data)==84
seen={}
print("case\tthreads\tranks\tseconds\tspeed_ratio\tefficiency\tcommunication_fraction\tbytes\timbalance")
for kind,workers in product(("strong","weak"),(1,2)):
    for n in (1,2,4):
        times=[]
        for rep in (1,2,3):
            rows=[r for r in data if r["case"]==kind and (int(r["threads"]),int(r["ranks"]),int(r["repeat"]))==(workers,n,rep)]
            assert [int(r["rank"]) for r in rows]==list(range(n))
            assert len({r["host"] for r in rows})==(2 if n==4 else 1)
            total=8192 if kind=="strong" else 4096*n
            for r in rows:
                assert r["steps"]=="20" and int(r["rounds"])==40
                assert int(r["communication_ns"])<=int(r["step_ns"])
                assert seen.setdefault(total,r["sha256"])==r["sha256"]
            assert sum(int(r["particles"]) for r in rows)==total*20
            slow=max(int(r["step_ns"]) for r in rows)
            ratio=sum(int(r["communication_ns"]) for r in rows)/sum(int(r["step_ns"]) for r in rows)
            load=max(int(r["particles"]) for r in rows)*n/(total*20)
            times.append([slow*1e-9,ratio,sum(int(r["bytes"]) for r in rows),load])
        time,comm,volume,load=map(median,zip(*times))
        if n==1:
            baseline=time
        speed=baseline/time
        eff=speed/n if kind=="strong" else speed
        print(kind,workers,n,f"{time:.6f}",f"{speed:.4f}",f"{eff:.4f}",f"{comm:.4f}",volume,f"{load:.4f}",sep="\t")
