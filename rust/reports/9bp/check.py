"""Check unique owners, complete halos and movement across each slab."""
from pathlib import Path
import csv

with Path(__file__).with_name("migration.tsv").open() as f:
    rows = [tuple(map(int,row)) for row in list(csv.reader(f,delimiter="\t"))[1:]]
assert [(n,t,r) for n,t,r,*_ in rows] == [
    (n,t,r) for n in (2,3,4) for t in range(4*n-1) for r in range(n)]
for n in (2,3,4):
    arrivals = 0
    for step in range(4*n-1):
        batch = [data for k,t,_,*data in rows if (k,t)==(n,step)]
        owned, ghosts, moved, owner, copies, molecules = map(sum,zip(*batch))
        assert (owned,owner,molecules)==(62,1,63)
        assert all(m==a+d and c<=a and d<=a and g<=b for a,b,c,d,g,m in batch)
        if step:
            arrivals += moved
            pos = min(step,4*n-1-step)
            if pos%2:
                assert batch[pos//2][0]==62 and ghosts==0
            else:
                assert ghosts==62 and copies==1
                assert all(a+b==62 for a,b,*_ in batch[pos//2-1:pos//2+1])
    assert arrivals>=2*(n-1)*62
    print(n, "ranks",4*n-1,"rounds",arrivals,"owner changes after first distribution")
