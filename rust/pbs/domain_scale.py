"""Generate constant-density inputs and collect rank-local P11 timings."""
import csv
from itertools import product
from pathlib import Path
import sys

root=Path(sys.argv[1])
cases=list(product(("strong","weak"),(1,2,4),(1,2)))
if sys.argv[2]=="prepare":
    template=Path("rust/tests/fixtures/pair/distributed.inp").read_text().split("start reactions")[0]
    template=template.replace("    R : 2\n","").replace("nItr = 33","nItr = 21").replace("trajWrite = 1","trajWrite = 20")
    for kind,n,_ in cases:
        count=8192 if kind=="strong" else 4096*n
        model=template.replace("A : 1",f"A : {count}").replace("40,40,40",f"{count//16},256,256")
        (root/f"{kind}-{n}.inp").write_text(model+"start reactions\nend reactions\n")
    sys.exit()

with (root/"timings.tsv").open("w") as f:
    w=csv.writer(f,delimiter="\t",lineterminator="\n")
    w.writerow("case ranks threads repeat rank host steps particles step_ns communication_ns rounds messages bytes sha256".split())
    for kind,n,threads in cases:
        placement=(root/f"placement-{n}-{threads}").read_text().split()
        assert len(placement)==n and len(set(placement))==(2 if n==4 else 1)
        for rep in (1,2,3):
            name=f"{kind}-{rep}-{n}-{threads}"
            digest=(root/f"{name}.digest").read_text().strip()
            for rank in range(n):
                with (root/name/f"traffic-{rank}.tsv").open() as src:
                    rows=list(csv.DictReader(src,delimiter="\t"))
                assert len(rows)==20
                assert all(int(row["rounds"])==2 and int(row["flags"])==0 for row in rows)
                def total(key):
                    return sum(int(r[key]) for r in rows)
                profile=(root/f"{name}-logs"/"1"/f"rank.{rank}"/"stderr").read_text().splitlines()
                metrics={r.split()[2]:int(r.split()[3]) for r in profile if r.startswith("collective_profile ")}
                assert metrics["broadcast"]==metrics["gather"]==0
                assert metrics["alltoall"]==84
                # Two argument calls, two hash calls and one publication barrier.
                assert metrics["allgather"]==5
                w.writerow([kind,n,threads,rep,rank,placement[rank],20,*map(total,"after step_ns communication_ns rounds messages bytes".split()),digest])
