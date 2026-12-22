"""Reconstruct newborn proposals and retries independently of the MPI layout."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from domain_coupled import frames
from domain_states import clock, layouts, seeds, sha, stream, tables

sphere = os.getenv('SPHERE', '0') == '1'
cases=('free','bound','cycle','mixed','shared','sparse')
dense={'mixed','shared','sparse'}
layouts=layouts + (('thirds','3x1x1',3,1,'-',0,24,3),
                   ('born','2x2x1',4,1,'-',0,4,0),
                   ('later','1x3x1',3,1,'born',4,24,3))
names=['A(x~L)','B(x)','A(x~H)','C(x~P)']
identity=[(0,0),(1,0),(0,1),(2,0)]
pairs=[(1,0,1.,1e7),(2,2,1.25,60),(3,2,1.4,120),(3,3,1.15,45)]
sinks=[(2,1.5e6),(3,1.e6)]


def config(case):
    if case=='free':
        return [(False,2,1e10,1.75)]
    if case in ('bound','cycle'):
        return [(True,2,1e10,1.75)]
    return [(False,2,4.e6,1.75),(False,3,3.e6,1.5),(True,3,6.e6,1.75),(True,2,8.e6,1.5)]


def prepare(root,base):
    folder=root/'input'
    folder.mkdir()
    for k in 'ABC':
        shutil.copy(base/f'{k}.mol',folder)
    for case in cases:
        coords=[(c,-.5 if c=='A' else .5,2*i-3,z) for c in 'AB' for i,z in enumerate([-19.5,0,0,19.5])]
        coords.append(('C',-11,0,0))
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {c} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
            for i,(c,x,y,z) in enumerate(coords)))
        text=f'''start parameters
    nItr=25
    timeStep=0.1
    timeWrite=1
    trajWrite={5 if case=='sparse' else 1}
    restartWrite=8
    assocDissocWrite=true
    bondedComplexWrite=4
end parameters
start boundaries
    WaterBox=[40,40,40]
end boundaries
start molecules
    A:4(x~L)
    B:4
    C:1(x~P)
end molecules
start reactions
'''
        if sphere:
            text = text.replace('WaterBox=[40,40,40]', 'isSphere=true\n    sphereR=20')
        def label(key):
            return 'total' if case=='shared' else key
        for left,right,sigma,rate in pairs:
            a,b=names[left],names[right]
            off=2e6 if left!=1 else {'bound':0,'cycle':1e10}.get(case,3e6)
            text+=f'''    {a} + {b} <-> {a[:-1]}!1).{b[:-1]}!1)
    onRate3Dka={rate}
    offRatekb={off}
    sigma={sigma}
    observeLabel={label('pairs')}

'''
        for bound,kind,rate,radius in config(case):
            parent='B(x!*).A(x~L!*)' if bound else 'A(x~L)'
            text+=f'''    {parent} -> {parent} + {names[kind]}
    rate={rate}
    creationRadius={radius}
    observeLabel={label('children')}

'''
        for kind,rate in sinks:
            text+=f'''    {names[kind]} -> NULL
    rate={rate}
    observeLabel={label('removed')}

'''
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str,row))+'\n' for row in layouts))
    for name,values in [('variants',cases),('seeds',seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))


def type_of(point):
    return identity.index(point[:2])


def reaction(a,b):
    first,second=type_of(a),type_of(b)
    for index,(x,y,radius,_) in enumerate(pairs):
        if (first,second)==(x,y) or (first,second)==(y,x):
            return index,first!=x,radius
    return None


def allowed(a,b):
    rule=reaction(a,b)
    return not rule or math.dist(a[2],b[2])>=rule[2]


def placement(origin,kind,radius,u,totals):
    for _ in range(1024):
        phi=next(u)*math.tau
        z=next(u)*2-1
        r=math.sqrt(1-z*z)
        axis=math.cos(phi)*r,math.sin(phi)*r,z
        pos=tuple(x+radius*d for x,d in zip(origin,axis))
        if (math.hypot(*pos) if sphere else max(map(abs,pos)))<=20:
            return (*identity[kind],pos,None)
        totals['wall']+=1
    raise AssertionError('wall placement')


def replay(case,seed,t,frame,previous,limit,totals):
    removed=set()
    trials={}
    next_id=limit
    old=[]
    for i,p in sorted(previous.items()):
        kind=type_of(p)
        if p[3] is None:
            if any(kind==source and next(stream(seed,t,i,5,index)) < -math.expm1(-rate*1e-7)
                   for index,(source,rate) in enumerate(sinks)):
                removed.add(i)
                continue
            old.append(p)
        if kind!=0:
            continue
        for j,(bound,k,rate,radius) in enumerate(config(case)):
            if bound!=(p[3] is not None) or next(stream(seed,t,i,6,j))>=-math.expm1(-rate*1e-7):
                continue
            trials[next_id]=(p[2],k,radius,stream(seed,t,i,9,j))
            next_id+=1
            totals['bound' if bound else 'free']+=1
            if not bound:
                assert p==frame[i]
            break
    created=set(range(limit,next_id))
    assert frame.keys()-previous.keys()==created and previous.keys()-frame.keys()==removed
    totals['removed']+=len(removed)
    pending=created
    poses={}
    while pending:
        for i in pending:
            poses[i]=placement(*trials[i],totals)
        pending=set()
        for i,p in sorted(poses.items()):
            conflict=any(not allowed(q,p) for q in old)
            concurrent=any(not allowed(poses[j],p) for j in range(limit,i))
            if conflict or concurrent:
                pending.add(i)
                totals['retry']+=1
                totals['concurrent']+=int(concurrent)
    for i,p in poses.items():
        q=frame[i]
        assert p[:2]==q[:2] and q[3] is None and math.dist(p[2],q[2])<1e-10, (i,p,q)
    events=[]
    for action,then,now in [('BOND',previous,frame),('BREAK',frame,previous)]:
        for i,p in sorted(now.items()):
            j=p[3]
            if j is None or i>j or then[i][3]==j:
                continue
            assert then[i][3] is None and then[j][3] is None
            _,reverse,_=reaction(p,now[j])
            order=(j,i) if reverse else (i,j)
            ends=','.join(f'{"ABC"[now[k][0]]},{k},0' for k in order)
            events.append(f'ITR:{t},{action},{ends}')
            totals['bonds' if action=='BOND' else 'breaks']+=1
    return next_id,created,removed,events


def decode(path,t,n,frame,next_id,counters,totals):
    folder=path/f'restart-{t}'
    header=(folder/'manifest').read_text().splitlines()[0].split()
    assert header[0]=='NRDM4' and list(map(int,header[4:]))==[n,next_id,len(frame)]
    owner={}
    sums=[0]*len(counters)
    encounters=[]
    for rank in range(n):
        data=(folder/f'rank-{rank}.bin').read_bytes()
        assert data[:5]==b'NRDS\x04'
        offset=5

        def read(fmt):
            nonlocal offset
            values=struct.unpack_from('<'+fmt,data,offset)
            offset+=struct.calcsize('<'+fmt)
            return values
        _,step,_,team,who,limit,live,cols=read('8Q')
        assert (step,team,who,limit,live,cols)==(t,n,rank,next_id,len(frame),len(sums))
        for i,c in enumerate(read('q'*cols)):
            sums[i]+=c
        while offset<len(data):
            tag,m=read('QQ')
            assert tag==0 and m in (1,2)
            ids=[]
            for _ in range(m):
                i,k,x,y,z,state=read('QQdddQ')
                assert i not in owner and frame[i][:3]==(k,state,(x,y,z))
                owner[i]=rank
                ids.append(i)
            for i in ids:
                assert frame[i][3]==(None if m==1 else ids[1-ids.index(i)])
            for _ in range(read('Q')[0]):
                peer,d,w,state=read('QddQ')
                i=ids[0]
                assert m==1 and peer>i and state==frame[peer][1]
                assert d>0 and math.isfinite(w) and w>0
                assert reaction(frame[i],frame[peer])
                encounters.append((i,peer))
        assert offset==len(data)
        totals['shards']+=1
    assert owner.keys()==frame.keys() and sums==counters
    for i,j in encounters:
        totals['history']+=1
        if j>=9:
            totals['later']+=1
            totals['remote']+=int(owner[i]!=owner[j])


def inspect(folder,reader,case,seed,layout,control):
    name,_,n,_,_,start,end,_=layout
    observed,digest=frames(folder,reader,n,start,end)
    if sphere:
        assert all(math.hypot(*p[2])<=20+1e-12 for frame in observed.values() for p in frame.values())
    if control is None:
        assert case!='sparse'
        control=observed
    shared=case=='shared'
    def merge(table):
        return subprocess.check_output([reader,'counts' if table=='copy_numbers' else 'observables',
                                        *(folder/f'DATA/{table}_time_{r}.dat' for r in range(n))])
    counts=merge('copy_numbers')
    obs=merge('observables')
    rows=tables(counts.decode())
    assert len(rows)==len(observed)+1
    assert rows[0][:6]==['Time (s)','A(x~L)','A(x~H)','B(x)','C(x~P)','C(x~Q)']
    expected=[['Time (s)','total'] if shared else ['Time (s)','children','pairs','removed']]
    events=[]
    totals=Counter()
    created=Counter()
    removed=Counter()
    limits={}
    for r in range(n):
        with (folder/f'events-{r}.tsv').open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                t=int(row['step'])
                assert limits.setdefault(t,int(row['allocated']))==int(row['allocated'])
                for key,tracker in [('created_ids',created),('removed_ids',removed)]:
                    if row[key]!='-':
                        tracker.update((t,int(i)) for i in row[key].split(','))
        with (folder/f'traffic-{r}.tsv').open() as f:
            traffic={row['step']:row['flags'] for row in csv.DictReader(f,delimiter='\t')}
        with (folder/f'exchange-{r}.tsv').open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                assert int(row['allgather_calls'])==2*int(traffic.pop(row['step']))
        assert not traffic
    limit=1+max(max(control[t]) for t in range(start+1))
    for t,current in observed.items():
        frame=control[t]
        sparse=case=='sparse' and t not in (start,end) and t%5
        assert current==({} if sparse else frame)
        if t>start:
            limit,births,deaths,changes=replay(case,seed,t,frame,control[t-1],limit,totals)
            for i in births:
                assert created.pop((t,i))==1
            for i in deaths:
                assert removed.pop((t,i))==1
            events.extend(changes)
            if sparse:
                totals['unsampled']+=len(changes)
        assert limits[t]==limit
        free=[0]*4
        dimers=[0]*4
        unpaired=[]
        for i,p in frame.items():
            k=type_of(p)
            if p[3] is None:
                free[k]+=1
                if k>=2:
                    for other in unpaired:
                        j,_,radius=reaction(other,p)
                        assert j>0 and math.dist(p[2],other[2])>=radius*(1-1e-10)
                    unpaired.append(p)
            elif i<p[3]:
                partner=frame[p[3]]
                index,_,r=reaction(p,partner)
                assert abs(math.dist(p[2],partner[2])-r)<1e-9
                dimers[index]+=1
        stamp,*fields=rows[t-start+1]
        assert clock(stamp)==t and list(map(int,fields))==[free[0],free[2],free[1],free[3],0,*dimers]
        born=limit-9
        lost=limit-len(frame)
        counters=[born-lost] if shared else [4+born,4-lost]
        if shared:
            expected.append([stamp,str(born-lost+sum(dimers))])
        elif t:
            expected.append([stamp,str(4+born),str(sum(dimers)),str(4-lost)])
        if t==end or (t!=start and t%8==0):
            decode(folder,t,n,frame,limit,counters,totals)
    assert not created and not removed
    assert tables(obs.decode())==expected
    changes=subprocess.check_output([reader,'changes','--ranks',str(n),folder])
    assert changes.decode().splitlines()==events
    for filename,raw in [('changes.dat',changes),('counts.dat',counts),('observables.dat',obs)]:
        (folder/filename).write_bytes(raw)
    return [case,seed,name,n,start,end,*(totals[k] for k in keys),digest,sha(counts),sha(obs),sha(changes)],control


keys='free bound removed wall retry concurrent bonds breaks unsampled shards history later remote'.split()


def check(root,reader):
    out=[]
    full={}
    compare={}
    for case in cases:
        for seed in seeds:
            control=full.get(seed) if case in ('shared','sparse') else None
            for layout in layouts:
                folder=root/case/str(seed)/layout[0]
                row,control=inspect(folder,reader,case,seed,layout,control)
                if case in dense:
                    full[seed]=control
                    assert compare.setdefault((seed,layout[0]),(row[-3],row[-1]))==(row[-3],row[-1])
                out.append(row)
            print(case,seed,'ok',flush=True)
    with (root/'birth.tsv').open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['variant','seed','case','ranks','first','last',*keys,
                         'frames_sha256','counts_sha256','observations_sha256','changes_sha256'])
        writer.writerows(out)


if __name__=='__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
