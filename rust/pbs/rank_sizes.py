"""Rebuild serial component-size tables from the public owner trajectories."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import sys

import domain_coupled
from rank_regions import ROOT, BIN, invoke, table, merged, digest

SOURCE = Path("rust/tests/fixtures/pair")
NAMES = "AR"
KIND = "AAAARRRR"
COLS = ("selection seed layout start end ranks workers balanced joins releases same mixed "
        "simultaneous both cross migrations frames reports pose counts transitions").split()


def prepare(folder, selection):
    folder.mkdir()
    for kind in NAMES:
        content = (SOURCE/(kind+".mol")).read_text()
        enabled = kind in selection
        content += f"\ncheckOverlap = True\ncountTransition = {enabled}\ntransitionMatrixSize = 4\n"
        (folder/(kind+".mol")).write_text(content)
    source = (SOURCE/"distributed_many.inp").read_text()
    source = source.replace("end parameters", "    overlapSepLimit = 0.1\n    transitionWrite = 1\nend parameters")
    (folder/"model.inp").write_text(source)
    shutil.copyfile(SOURCE/"distributed_many.txt",folder/"initial.txt")


def contacts(state):
    assert sorted(state)==list(range(8))
    bonds = set()
    for i,(kind,site,xyz,other) in state.items():
        assert NAMES[kind]==KIND[i] and site==0
        if other is not None:
            assert state[other][-1]==i and i!=other
            bonds.add(tuple(sorted((i,other))))
    return bonds


def groups(links):
    paired = {i for edge in links for i in edge}
    assert len(paired)==len(links)*2
    return sorted(links)+[(i,) for i in range(8) if i not in paired]


class Record:
    def __init__(self,name):
        self.name=name
        self.clock=[0]*len(KIND)
        self.last=0
        self.matrix=[[0]*4 for _ in range(4)]
        self.times=[[] for _ in range(4)]

    def add(self,to,source,weight):
        if to and source:
            self.matrix[to-1][source-1]+=weight
            assert self.matrix[to-1][source-1]>=0

    def event(self,old,t,edge,merge):
        # R is first in the mixed R + A rule, despite its larger ID.
        x,y=edge
        if KIND[x]!=KIND[y]:
            x,y=y,x
        a,b=int(self.name==KIND[x]),int(self.name==KIND[y])
        origin=self.clock[x]
        if b:
            elapsed=t-self.last
            if elapsed:
                for part in groups(old):
                    if x not in part and y not in part:
                        size=sum(KIND[i]==self.name for i in part)
                        self.add(size,size,elapsed)
            if merge:
                self.times[b-1].append(t-self.clock[y])
                if a:
                    self.times[a-1].append(t-origin)
                    origin=t
                for size in [a,b]:
                    self.add(a+b,size,1)
                    self.add(size,size,elapsed-1)
                self.add(b,b,elapsed)
            else:
                self.times[a+b-1].append(t-origin)
                origin=t
                self.add(a,a+b,1)
                self.add(b,a+b,1)
                self.add(a+b,a+b,elapsed-1)
            self.last=t
        self.clock[x]=origin
        self.clock[y]=origin if merge else t

    def check_matrix(self,rows,t):
        assert next(rows)==self.name
        for expected in self.matrix:
            row=list(map(int,next(rows).split()))
            assert row==expected,(t,self.name,row,expected)

    def check_lifetimes(self,rows,t):
        assert next(rows)==self.name
        for i,samples in enumerate(self.times,1):
            assert next(rows)==f"size of the cluster:{i}"
            values=list(map(float,next(rows).split()))
            ticks=[round(x*1e7) for x in values]
            assert all(abs(n*1e-7-v)<1e-15 for n,v in zip(ticks,values))
            assert ticks==sorted(samples),(t,self.name,i,ticks,samples)


def check(path,selection,states,start,end,n):
    records=[Record(kind) for kind in NAMES if kind in selection]
    report=path/"transition_matrix_time.dat"
    rows=iter(report.read_text().splitlines())
    logs=[table(path/f"events-{r}.tsv") for r in range(n)]
    assert all(len(part)==end-start+1 for part in logs)
    totals=[0]*8
    old=set()
    for t in range(end+1):
        now=contacts(states[t])
        losses,gains=old-now,now-old
        events=[(edge,False) for edge in sorted(losses)]+[(edge,True) for edge in sorted(gains)]
        assert len({i for edge,_ in events for i in edge})==2*len(events)
        for edge,merge in events:
            for record in records:
                record.event(old,t,edge,merge)
        old=now
        if t<start:
            continue
        entries=[part[t-start] for part in logs]
        assert all(int(r["step"])==t for r in entries)
        def total(key):
            return sum(int(r[key]) for r in entries)
        assert total("particles")==8 and total("dimers")==len(now)
        if t>start:
            assert total("associations")==len(gains) and total("releases")==len(losses)
            same=sum(KIND[a]==KIND[b] for (a,b),_ in events)
            values=(len(gains),len(losses),same,len(events)-same,int(len(events)>1),
                    int(bool(gains and losses)),total("cross"),total("migrated_dimers"))
            totals=[a+b for a,b in zip(totals,values)]
        time=next(rows)
        assert time.startswith("time: ") and abs(float(time[6:])-t*1e-7)<1e-15
        assert next(rows).strip()=="transition matrix for each mol type:"
        for record in records:
            record.check_matrix(rows,t)
        assert next(rows).strip()=="lifetime for each mol type:"
        for record in records:
            record.check_lifetimes(rows,t)
        if t==end or t>start and t%8==0:
            head=(path/f"restart-{t}/manifest").read_text().splitlines()[0].split()
            if records:
                assert head[0]=="NRDM7"
                assert list(map(int,head[-len(records):]))==[r.last for r in records]
            else:
                assert head[0]=="NRDM1"
    assert list(rows)==[]
    return totals,sha256(report.read_bytes()).hexdigest()


def trial(base,seed,selection,out):
    layouts=[
        ("plain",0,24,1,1,False),
        ("one",0,24,1,1,False),
        ("four",0,24,4,1,True),
        ("pause",0,8,2,2,False),
        ("resumed",8,24,4,1,False),
    ]
    totals=[0]*8
    for layout,start,end,n,workers,balance in layouts:
        args=["-s",str(seed),"-c","initial.txt"]
        if start:
            args=["-r",f"{seed}-pause/restart-{start}/manifest"]
        enabled="" if layout=="plain" else selection
        path=invoke(base/(enabled or "plain"),f"{seed}-{layout}",args,end,n,workers,balance)
        frames,pose=domain_coupled.frames(path,BIN/"nerdss-data",n,start,end,cache=False)
        counts=merged("counts",*(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
        assert len(counts)==end-start+2
        if layout=="plain":
            control=frames
            values=counts
        else:
            assert frames=={t:control[t] for t in frames}, (layout,seed)
            assert counts==[values[0],*values[1+start:2+end]]
        history=dict(frames)
        if start:
            history.update({t:control[t] for t in range(start)})
        details,report=check(path,enabled,history,start,end,n)
        if layout=="four":
            totals=details
        out.writerow([selection,seed,layout,start,end,n,workers,int(balance),*details,
                      len(frames),end-start+1,pose,digest(counts),report])
    return totals


def main(selection):
    assert selection in ("AR","R")
    prepare(ROOT/"plain","")
    prepare(ROOT/selection,selection)
    with (ROOT/(selection+".tsv")).open("x") as stream:
        out=csv.writer(stream,delimiter="\t",lineterminator="\n")
        out.writerow(COLS)
        summary=[0]*8
        for seed in (1,17,123,832):
            totals=trial(ROOT,seed,selection,out)
            summary=[a+b for a,b in zip(summary,totals)]
            print(selection,seed,totals)
            stream.flush()
        print("four-rank totals",summary)
        assert all(summary[i]>0 for i in (0,1,2,3,4,6,7))


if __name__=="__main__":
    assert __debug__
    main(sys.argv[2])
