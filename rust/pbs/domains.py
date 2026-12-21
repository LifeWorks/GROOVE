"""Independently reconstruct owner, event, halo and bond invariants."""
import csv
import hashlib
import math
import sys
from pathlib import Path

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

def check(folder,n):
    frames = [{} for _ in range(33)]
    events = []
    for rank in range(n):
        table = rows(folder/f"events-{rank}.tsv")
        assert [int(r["step"]) for r in table] == list(range(33))
        events.append(table)
        for row in rows(folder/f"particles-{rank}.tsv"):
            step, key = int(row["step"]), int(row["id"])
            assert key not in frames[step]
            frames[step][key] = (rank, row)
    previous = None
    migrated = False
    complete = False
    cross = False
    totals = [0]*5
    digest = hashlib.sha256()
    cutoff = 2 + 1.5 * math.sqrt(6) * 4
    for t,frame in enumerate(frames):
        assert sorted(frame)==[0,1,2]
        positions = {i:tuple(float(r[a]) for a in "xyz") for i,(_,r) in frame.items()}
        owners = [0]*n
        ghosts = [0]*n
        dimers = [0]*n
        partner = None
        for i,(rank,r) in sorted(frame.items()):
            assert int(r["kind"]) == int(i>0)
            digest.update(("\t".join(r.values())+"\n").encode())
            anchor = i
            if r["partner"] != "-":
                j = int(r["partner"])
                assert frame[j][0] == rank and frame[j][1]["partner"] == str(i)
                assert i != j and min(i,j) == 0
                assert abs(math.dist(positions[i],positions[j])-2)<1e-9
                anchor = min(i,j)
                if i==0:
                    partner=j
                    dimers[rank]+=1
            x,y,z = positions[anchor]
            assert rank == (int(x>=0) if n>1 else 0)+(2*int(y>=0) if n==4 else 0)
            owners[rank]+=1
            for dest in range(n):
                if dest==rank:
                    continue
                if n>1 and positions[i][0]*(1 if dest%2 else -1)<-cutoff:
                    continue
                if n==4 and positions[i][1]*(1 if dest>=2 else -1)<-cutoff:
                    continue
                ghosts[dest]+=1
        for k,wanted in zip(("particles","dimers","ghosts"),(owners,dimers,ghosts)):
            assert [int(table[t][k]) for table in events]==wanted, (folder,t,k,wanted)
        counts = [sum(int(table[t][k]) for table in events) for k in
                  ("proposals","associations","cross","releases","migrated_dimers")]
        totals = [a+b for a,b in zip(totals,counts)]
        offers,on,boundary,off,moved = counts
        assert on == int(partner is not None and previous is None)
        assert off == int(previous is not None and partner is None)
        assert on <= offers and boundary<=on
        assert moved == int(partner is not None and t>0 and frame[0][0]!=frames[t-1][0][0])
        if t==1:
            assert offers==2 and on==1 and boundary==int(n>1)
        if on:
            cross = bool(boundary)
            migrated = False
        if previous is not None and partner is not None:
            assert partner==previous
            migrated |= bool(moved)
        if off and cross and migrated:
            complete=True
        if partner is None:
            assert min(math.dist(positions[0],positions[i]) for i in (1,2))>=2-1e-9
        previous=partner
    return [*totals,int(complete),digest.hexdigest()]

root=Path(sys.argv[1])
cycles=0
with (root/"domains.tsv").open("w") as f:
    out=csv.writer(f,delimiter="\t",lineterminator="\n")
    out.writerow("seed mode ranks proposals associations cross releases migrations cycle sha256".split())
    for seed in (1,17,123,832):
        baseline=None
        for mode,n in (("mpi",1),("mpi",2),("mpi",4),("hybrid",2)):
            stats=check(root/str(seed)/f"{mode}-{n}",n)
            out.writerow([seed,mode,n,*stats])
            assert baseline in (None,stats[-1])
            baseline=stats[-1]
            cycles+=stats[-2]
assert cycles>0
print(cycles,"cross-domain captures followed by dimer migration and release")
