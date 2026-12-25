"""Decode owner clocks, prior observation times and additions independently."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import struct
import sys

import domain_coupled
from rank_regions import ROOT, BIN, invoke, merged, digest

GUI=Path("rust/tests/fixtures/gui")
COLS=("mode tracked segment ranks threads start end templates owners_read empty_shards "
      "frames reports joins releases births last_live next_id pose counts histories output").split()


def prepare(folder,child,tracked):
    folder.mkdir()
    for k in "AB":
        text=(GUI/(k+".mol")).read_text()
        if not tracked:
            text=text.replace("countTransition = True","countTransition = False")
        (folder/(k+".mol")).write_text(text)
    for k in "CD":
        src=GUI/"state/B.mol" if k=="C" and not child else GUI/"B.mol"
        (folder/(k+".mol")).write_text(src.read_text().replace("Name = B","Name = "+k))
    text=(GUI/("child.inp" if child else "bind.inp")).read_text()
    text=text.replace("A : 12","A : 3" if child else "A : 1").replace("B : 4","B : 1")
    text=text.replace("restartWrite = 100","restartWrite = 1").replace("rate = 100000","rate = 2e6\n    creationRadius = 3.5")
    assert ("creationRadius = 3.5" in text)==child
    (folder/"model.inp").write_text(text)
    first,last=Path("rust/tests/fixtures/pair/contact.txt").read_text().replace("COM    R","COM    B").splitlines()
    rows=[first,last]
    if child:
        rows=[first,"ATOM      2 COM    A     2     -20.000   8.000   0.000",
              "ATOM      3 COM    A     3      20.000   8.000   0.000",
              last.replace("ATOM      2","ATOM      4").replace("B     2","B     4")]
    (folder/"contact.txt").write_text("\n".join(rows)+"\n")
    for name,rate in [("fast","1e10"),("slow","99.15")]:
        (folder/(name+".inp")).write_text(f"""start reactions
A(s)+B(s)<->A(s!1).B(s!1)
onRate3Dka = 988.19
offRatekb = {rate}
end reactions
""")
    c="C : 2" if child else "C : 2 (s~U)"
    extra="" if child else """start reactions
A(s)+C(s~U)<->A(s)+C(s~P)
onRate3Dka=988.19
offRatekb=99.15
sigma=2
observeLabel=converted
end reactions
"""
    for name,line,period,rxn in [("c",c,2,extra),("d","D : 1",3,"")]:
        (folder/(name+".inp")).write_text(f"""start parameters
transitionWrite={period}
end parameters
start molecules
{line}
end molecules
{rxn}""")


def matrix():
    return [[0]*16 for _ in range(16)]


def decode(folder,t,n,child,types,frame):
    root=folder/f"restart-{t}"
    manifest=(root/"manifest").read_text().splitlines()
    head=manifest[0].split()
    assert head[0]=="NRDM7" and len(manifest)==n+1
    model,step,seed,ranks,history,batches,*rest=map(int,head[1:])
    assert (step,ranks)==(t,n)
    starts,rest=rest[:batches],rest[batches:]
    if child:
        cursor,live,*rest=rest
        assert live==len(frame) and cursor==max(frame)+1
    else:
        cursor=len(frame)
    assert len(rest)==len(types)
    tables={k:[v,matrix(),[[] for _ in range(16)]] for k,v in zip(types,rest)}
    groups={}
    empty=0
    for rank in range(n):
        data=(root/f"rank-{rank}.bin").read_bytes()
        assert data[:5]==b"NRDS\x07"
        words=iter(struct.unpack("<"+"Q"*((len(data)-5)//8),data[5:]))
        def take(size):
            return [next(words) for _ in range(size)]
        assert take(7)==[model,t,seed,n,rank,history,batches]
        assert take(batches)==starts
        if child:
            assert take(2)==[cursor,live]
        take(next(words))
        for last,values,samples in tables.values():
            assert next(words)==last
            for row in values:
                for i in range(16):
                    row[i]+=next(words)
            for bin_ in samples:
                bin_.extend(take(next(words)))
        total=0
        for marker in words:
            assert [marker,*take(2)]==[0,0,0]
            clock=take(next(words))
            assert len(clock)==len(types)
            tag=next(words)
            count=next(words) if tag==0 else tag
            sourced=count==0
            if sourced:
                count=next(words)
            assert count in (1,2)
            members=[]
            for _ in range(count):
                key,kind=take(2)
                position=tuple(struct.unpack("<d",struct.pack("<Q",v))[0] for v in take(3))
                state=next(words) if tag==0 else 0
                assert frame[key][:3]==(kind,state,position)
                members.append(key)
                assert key not in groups
                groups[key]=clock
            for key in members:
                assert frame[key][3]==next((j for j in members if j!=key),None)
            take(next(words)*(3+int(tag==0)+int(sourced)))
            total+=count
        empty+=int(total==0)
    assert groups.keys()==frame.keys()
    for _,_,samples in tables.values():
        for bucket in samples:
            bucket.sort()
    return starts,cursor,groups,tables,empty


def ordered(values):
    return sha256(repr(values).encode()).hexdigest()


def validate_clock(old,now,t,previous,current,types):
    allocations,cursor,original,history=previous
    starts,next_id,groups,tables=current
    assert allocations==starts and next_id>=cursor
    assert now.keys()-old.keys()==set(range(cursor,next_id))
    assert old.keys()<=now.keys()
    clocks={i:list(v) for i,v in original.items()}
    for i in now.keys()-old.keys():
        clocks[i]=[t]*len(types)
    joins=releases=0
    samples=[]
    for i,(k,_,_,partner) in old.items():
        if k!=0 or partner==now[i][3]:
            continue
        if partner is None:
            peer=now[i][3]
            assert now[peer][0]==1
            if "B" in types:
                samples.append(t-original[peer][types.index("B")])
            clocks[peer]=list(clocks[i])
            joins+=1
        else:
            assert now[i][3] is None and now[partner][3] is None
            clocks[partner]=[t]*len(types)
            if "B" in types:
                index=types.index("B")
                samples.append(t-original[i][index])
                clocks[i][index]=t
            releases+=1
    assert clocks==groups,(t,clocks,groups)
    for name,(last,cells,bins) in history.items():
        if name=="B" and samples:
            cells=[row[:] for row in cells]
            bins=[row[:] for row in bins]
            count=sum(1 for p in now.values() if p[0]==1)
            cells[0][0]+=(t-last)*(count+int(not releases))
            bins[0]=sorted(bins[0]+samples)
            last=t
        assert tables[name]==[last,cells,bins],(t,name,last,tables[name][0])
    return joins,releases,next_id-cursor


def check_report(path,history,first,end,period):
    rows=iter((path/"transition_matrix_time.dat").read_text().splitlines())
    reports=0
    for t in range(first,end+1):
        if t not in (first,end) and t%period:
            continue
        reports+=1
        data=history[t][-1]
        line=next(rows)
        assert line.startswith("time: ") and abs(float(line[6:])-t*1e-7)<1e-15
        assert next(rows).strip()=="transition matrix for each mol type:"
        for name,(_,cells,_) in data.items():
            assert next(rows)==name
            assert [list(map(int,next(rows).split())) for _ in range(16)]==cells
        assert next(rows).strip()=="lifetime for each mol type:"
        for name,(_,_,bins) in data.items():
            assert next(rows)==name
            for i,samples in enumerate(bins,1):
                assert next(rows)==f"size of the cluster:{i}"
                observed=list(map(float,next(rows).split()))
                assert len(observed)==len(samples)
                assert all(abs(x-v*1e-7)<1e-15 for x,v in zip(observed,samples))
    assert list(rows)==[]
    return reports


def origin_clock(history,frame,t,types,previous):
    starts,cursor,groups,tables=history
    first=starts[-1]
    count=2 if t==1 else 1
    assert cursor==first+count
    assert tables[types[-1]]==[t,matrix(),[[] for _ in range(16)]]
    for i in range(first,cursor):
        assert groups[i]==[t]*len(types)
    if previous:
        prior,before=previous
        assert starts==before[0]+[before[1]]
        assert {i:frame[i] for i in prior}==prior
        for i in prior:
            assert groups[i]==before[2][i]+[t]
        for key,value in before[3].items():
            assert tables[key]==value
    else:
        assert t==1 and len(starts)==1
        for i in range(first):
            assert groups[i][-1]==1


def flags(names):
    return [arg for tag in names for arg in ("-a",tag+".inp")]


def branch(folder, mode, tracked, stage, source, prior, names, out):
    start,end,period,kinds=(1,5,2,"C") if stage==1 else (5,10,3,"CD")
    types=("AB" if tracked else "")+kinds
    switches=flags(["fast","c"] if stage==1 else ["fast","c","slow","d"])
    pause=f"s{stage}-pause"
    extra=["-r",f"{pause}/restart-{start}/manifest"]
    base={}
    first_history=None
    results={}
    for label,n,workers,stop,args in [
        ("pause",2,2,start,source),
        ("one",1,1,end,source),
        ("other",4,1,end,names),
        ("continue",4,1,end,extra),
    ]:
        name=f"s{stage}-{label}"
        path=invoke(folder,name,args+switches,stop,n,workers,balance=label=="other")
        frames,pose=domain_coupled.frames(path,BIN/"nerdss-data",n,start,stop,cache=False)
        counts=merged("counts",*(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
        assert len(counts)==len(frames)+1
        history={}
        empty=files=0
        totals=[0]*3
        for t,frame_now in frames.items():
            if t==start and label!="pause":
                history[t]=first_history
            else:
                *data,idle=decode(path,t,n,mode=="child",types,frame_now)
                history[t]=data
                empty+=idle
                files+=n
            if t==start:
                if label=="pause":
                    first_history=history[t]
                    origin_clock(first_history,frame_now,start,types,prior)
                    base[t]=(frame_now,history[t])
            else:
                delta=validate_clock(frames[t-1],frame_now,t,history[t-1],history[t],types)
                totals=[a+b for a,b in zip(totals,delta)]
            current=frame_now,history[t]
            if label=="one" and t!=start:
                base[t]=current
            else:
                assert base[t]==current,(mode,tracked,name,t)
        reports=check_report(path,history,start,stop,period)
        record=[mode,int(tracked),name,n,workers,start,stop,types,files,empty,
                len(frames),reports,*totals,len(frames[stop]),history[stop][1],pose,
                digest(counts),ordered([(t,h[0],h[1],sorted(h[2].items()),h[3]) for t,h in history.items()]),
                sha256((path/"transition_matrix_time.dat").read_bytes()).hexdigest()]
        if label in ("other","continue"):
            assert record[-4:]==results["one"][-4:]
        results[label]=record
        out.writerow(record)
        print(*record[:-4])
    return base[end]


def main(mode):
    assert mode in ("fixed","child")
    with (ROOT/(mode+".tsv")).open("x") as stream:
        out=csv.writer(stream,delimiter="\t",lineterminator="\n")
        out.writerow(COLS)
        for tracked in (True,False):
            folder=ROOT/("on" if tracked else "off")
            prepare(folder,mode=="child",tracked)
            invoke(folder,"serial",["-s","1","-c","contact.txt","--export-cpp"],1)
            native=["-s","1","--import-native","serial/restart.rsdat"]
            text=["-s","1","--import-cpp","serial/restart.dat"]
            invoke(folder,"parent",native,1,2)
            parent=["-r","parent/restart-1/manifest"]
            # Compare the first edit through both serial formats and a
            # point shard. The second edit starts from the two layouts.
            left=branch(folder,mode,tracked,1,native,None,text,out)
            same=invoke(folder,"staged",parent+flags(["fast","c"]),5,4)
            frames,_=domain_coupled.frames(same,BIN/"nerdss-data",4,1,5,cache=False)
            *saved,_=decode(same,5,4,mode=="child","ABC" if tracked else "C",frames[5])
            assert (frames[5],saved)==left
            direct=["-r","s1-one/restart-5/manifest"]
            other=["-r","staged/restart-5/manifest"]
            right=branch(folder,mode,tracked,2,direct,left,other,out)
            if mode=="child":
                assert right[1][1]>7
            stream.flush()


if __name__=="__main__":
    assert __debug__
    main(sys.argv[2])
