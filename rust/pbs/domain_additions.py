"""Replay spatial point additions, range identities and prefix continuations."""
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
from domain_states import clock, sha, stream, tables

sphere=os.getenv("SPHERE", "0")=="1"
cases=('plain','contact','disabled','dynamic')
shape=None
if os.getenv('CONSTRAINT'):
    assert not sphere
    import domain_constraints as shape
    cases=shape.variants
seeds=(1,17,832,5)
if shape and shape.mode=='combined':
    seeds+=(2,3,7,123)
prefix='rate+add+change'
complete=prefix+'+more+last'
layouts=(
    ('base','1x1x1',1,1,'-',0,10,0,''),
    ('parallel','2x2x1',4,1,'-',0,10,3,''),
    ('rate','1x1x2',2,2,'parallel',1,1,0,'rate'),
    ('add','3x1x1',3,1,'rate',1,1,0,'rate+add'),
    ('change','1x1x1',1,1,'add',1,1,0,prefix),
    ('more','2x2x1',4,1,'change',1,1,0,prefix+'+more'),
    ('last','1x2x1',2,2,'more',1,1,0,complete),
    ('direct','1x1x1',1,1,'base',1,10,0,complete),
    ('all','1x2x2',4,1,'parallel',1,10,2,complete),
    ('staged','1x1x3',3,1,'last',1,10,4,complete),
    ('restart','1x1x2',2,2,'all',5,10,2,complete),
    ('first','2x1x2',4,1,'base',3,8,3,prefix),
    ('batch','1x1x1',1,1,'parallel',3,3,0,prefix),
    ('split','3x1x1',3,1,'batch',3,8,2,prefix),
    ('pause','1x1x2',2,2,'split',7,7,0,complete),
    ('later','1x1x1',1,1,'first',7,10,0,complete),
    ('twice','2x2x1',4,1,'pause',7,10,0,complete),
    ('final','2x1x1',2,2,'twice',9,10,2,complete),
)
peers={'parallel':'base','all':'direct','staged':'direct','restart':'direct',
       'split':'first','twice':'later','final':'later'}


def contact(case):
    return case in ('contact','disabled')


def names(case,batches):
    if shape:
        return ('BD','BDUG','BDUGE')[batches]
    start='BDF' if case=='dynamic' else ('AB' if contact(case) else 'BD')
    first='UG' if case=='dynamic' else 'CG'
    return start+first*int(batches>=1)+'E'*int(batches>=2)


def prepare(root,base):
    folder=root/'input'
    folder.mkdir()
    if shape:
        shape.prepare(folder,base)
    else:
        prepare_bulk(folder,base)
    for key,values in [('variants',cases),('seeds',seeds)]:
        (folder/key).write_text(''.join(f'{v}\n' for v in values))
    (folder/'layouts').write_text(''.join(' '.join(map(str,row)).rstrip()+'\n' for row in layouts))


def prepare_bulk(folder,base):
    for name in 'ABC':
        shutil.copy(base/f'{name}.mol',folder)
    for name in 'DEFGU':
        (folder/f'{name}.mol').write_text((base/'B.mol').read_text().replace('Name = B','Name = '+name))
    for case in cases:
        def pair(a,b,on,off,sigma=None,label='pairs',target=None):
            product=(a[:-1]+'!1).'+b[:-1]+'!1)') if target is None else (target+' + '+b)
            s=f'{a} + {b} <-> {product}\nonRate3Dka={on}\noffRatekb={off}\n'
            if sigma is not None:
                s+=f'sigma={sigma}\nobserveLabel={label}\n'
            return s+'\n'
        def old(on,off,r=None):
            if contact(case):
                return pair('A(x~L)','B(x)',on,off,r,'net','A(x~H)')
            return pair('B(x)','D(x)',on,off,r)
        def added(on,off,r=None):
            if case=='dynamic':
                return pair('U(x)','B(x)',on,off,r)
            return pair('C(x~P)','B(x)',on,off,r,'net','C(x~Q)')
        def write(key,rules,extra=''):
            (folder/f'{case}-{key}.inp').write_text(extra+'start reactions\n'+rules+'end reactions\n')
        order=names(case,0)
        copies='\n'.join(k+(':1(x~L)' if k=='A' else ':1') for k in order)
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{0:8.3f}{0:8.3f}\n'
            for i,(k,x) in enumerate(zip(order,(-.5,.5,5.)))))
        text=f'''start parameters
nItr=11
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
end parameters
start boundaries
WaterBox=[12,12,12]
end boundaries
start molecules
{copies}
end molecules
start reactions
'''
        if sphere:
            text=text.replace('WaterBox=[12,12,12]','isSphere=true\nsphereR=6')
        if case=='dynamic':
            text+=old(1e7,0,1)+'''B(x!*).D(x!*) -> B(x!*).D(x!*) + F(x)
rate=1e10
creationRadius=1.75

F(x) -> NULL
rate=1e10

'''
        else:
            text+=old(988.19,700 if contact(case) else 2e6,1)
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
        write('rate',old(190,140 if contact(case) else 0))
        first='U:16' if case=='dynamic' else 'C:8(x~P),8(x~Q)'
        reaction=added(200,200 if case!='dynamic' else 2e6,2.75)
        if case=='dynamic':
            reaction+=pair('U(x)','U(x)',100,1e6,1.5)
        else:
            reaction+=pair('C(x~P)','C(x~Q)',100,1e6,1.5)
        reaction+=pair('G(x)','G(x)',140,2e6,2)
        write('add',reaction,f'start molecules\n{first}\nG:3\nend molecules\n')
        write('change',added(320,3e6 if case=='dynamic' else 180))
        x='U(x)' if case=='dynamic' else 'C(x~Q)'
        second=(pair('E(x)',x,85,3e6,1.75)+pair('E(x)','E(x)',120,3e6,1.5)
                +pair('E(x)','G(x)',150,1e6,2)+pair('E(x)','B(x)',75,2e6,1.75))
        write('more',second,'start molecules\nE:12\nend molecules\n')
        off={'dynamic':0,'plain':3e6,'contact':70,'disabled':0}[case]
        write('last',old(250,off))


def key(name,p):
    return name+str(p[1])


def rules(case,batches,disabled):
    if shape:
        return shape.rules(batches)
    old=[('A0','B0',1,True)] if contact(case) else [('B0','D0',1,False)]
    if contact(case) and not disabled:
        old.append(('A1','B0',1,True))
    if batches:
        old.extend([('U0','B0',2.75,False),('U0','U0',1.5,False)] if case=='dynamic'
                   else [('C0','B0',2.75,True),('C1','B0',2.75,True),('C0','C1',1.5,False)])
        old.append(('G0','G0',2,False))
    if batches==2:
        old.extend([('E0','U0' if case=='dynamic' else 'C1',1.75,False),
                    ('E0','E0',1.5,False),('E0','G0',2,False),('E0','B0',1.75,False)])
    return old


def channel(table,order,a,b):
    x,y=(key(order[p[0]],p) for p in (a,b))
    for i,(p,q,r,c) in enumerate(table):
        if (x,y)==(p,q) or (x,y)==(q,p):
            return i,r,c,x!=p
    return None


def place(frame,limit,case,seed,t,batch,stats):
    order=names(case,batch)
    active=rules(case,batch,False)
    spec=([('U',0,16)] if case=='dynamic' else [('C',0,8),('C',1,8)])+[('G',0,3)]
    if batch==2:
        spec=[('E',0,12)]
    if shape:
        spec=shape.specs[batch-1]
    plans={}
    for letter,state,size in spec:
        kind=order.index(letter)
        for _ in range(size):
            i=limit
            limit+=1
            plans[i]=kind,state,stream(seed,t,i,10,kind)
    positions={}
    pending=set(plans)
    while pending:
        for i in pending:
            k,s,rng=plans[i]
            if shape:
                positions[i]=k,s,shape.draw(order[k],rng),None
                continue
            while True:
                point=tuple(12*next(rng)-6 for _ in range(3))
                if not sphere or math.hypot(*point)<=6:
                    break
                stats['wall_retry' if i in positions else 'wall_first']+=1
            positions[i]=k,s,point,None
        pending=set()
        for i,p in sorted(positions.items()):
            hits=set()
            for j,q in {**frame,**positions}.items():
                if j>=i:
                    continue
                rule=channel(active,order,p,q)
                if rule and math.dist(p[2],q[2])<rule[1]:
                    if shape and shape.different_tracks(order,p,q):
                        stats['separate']+=1
                        continue
                    hits.add('simultaneous' if j in positions else 'bound' if q[3] is not None else 'prior')
            if hits:
                stats.update(hits)
                stats['retries']+=1
                pending.add(i)
        assert stats['retries']<10000
    stats['added']+=len(positions)
    return {**frame,**positions},limit


def decode(path,t,n,case,order,frame,starts,limit,stats,ids,active):
    folder=path/f'restart-{t}'
    text=(folder/'manifest').read_text().splitlines()
    tag,model,step,seed,size,*fields=text[0].split()
    assert int(step)==t and int(size)==n and len(text)==n+1
    assert ids.setdefault(active,model)==model and len(set(ids.values()))==len(ids)
    version=6 if starts else (5 if active else 4 if case=='dynamic' else 3 if contact(case) else 1)
    assert tag==f'NRDM{version}'
    extra=list(map(int,fields))
    if version>=5:
        if extra[0]!=int(model):
            stats['old_rates']+=1
    expect=([len(starts),*starts] if starts else [])+([limit,len(frame)] if case=='dynamic' else [])
    assert extra[int(version>=5):]==expect
    counted='C' in order or 'A' in order
    observed=sum(p[1] for p in frame.values())
    recorded=0
    histories={}
    seen=set()
    for rank in range(n):
        data=(folder/f'rank-{rank}.bin').read_bytes()
        assert data[:5]==b'NRDS'+bytes([version])
        pos=5
        def read(fmt):
            nonlocal pos
            res=struct.unpack_from('<'+fmt,data,pos)
            pos+=struct.calcsize('<'+fmt)
            return res
        assert read('5Q')==(int(model),t,int(seed),n,rank)
        assert list(read('Q'*len(extra)))==extra
        if version>=2:
            cols,=read('Q')
            assert cols==int(counted)
            recorded+=sum(read('q'*cols))
        while pos<len(data):
            m,=read('Q')
            assert (m==0)==counted
            if counted:
                m,=read('Q')
            sourced=m==0
            if sourced:
                m,=read('Q')
            assert m in (1,2)
            group=[]
            for _ in range(m):
                i,k,x,y,z=read('QQddd')
                s=read('Q')[0] if counted else 0
                assert i not in seen and frame[i][:3]==(k,s,(x,y,z))
                group.append(i)
                seen.add(i)
            for i in group:
                assert frame[i][3]==(None if m==1 else group[1-group.index(i)])
            for _ in range(read('Q')[0]):
                j,r,w=read('Qdd')
                i=group[0]
                assert m==1 and i<j and j in frame
                assert r>0 and math.isfinite(w) and w>0
                peer=src=0
                if counted:
                    peer=read('Q')[0]
                    assert peer==frame[j][1]
                if sourced:
                    src=read('Q')[0]
                    stats['sourced']+=int(src!=0)
                assert (i,j) not in histories, (path,t,i,j)
                histories[i,j]=(r,w,peer,src)
                stats['history']+=1
                stats['new_peer']+=int(bool(starts) and j>=starts[0])
        assert pos==len(data)
        stats['shards']+=1
    assert seen==frame.keys()
    # Eight appended C points start in Q. State labels accumulate
    # signed changes since their insertion, independent of initial Q.
    assert recorded==observed-8*int('C' in order),(recorded,observed)
    return (model, extra[0] if version>=5 else None, histories)


def changes(t,old,now,table,order,stats):
    result=[]
    for action,then,current in [('BOND',old,now),('BREAK',now,old)]:
        for i,p in sorted(current.items()):
            j=p[3]
            if j is None or j<i or then[i][3]==j:
                continue
            assert then[i][3] is None and then[j][3] is None
            _,_,switch,reverse=channel(table,order,p,current[j])
            assert not switch
            ids=[j,i] if reverse else [i,j]
            ends=','.join(f'{order[current[k][0]]},{k},0' for k in ids)
            result.append(f'ITR:{t},{action},{ends}')
            stats['bonds' if action=='BOND' else 'breaks']+=1
    stats['switches']+=sum(int(p[1]!=old[i][1]) for i,p in now.items() if i in old)
    return result


def expected(frame,table,order):
    free=Counter()
    pairs=Counter()
    for i,p in frame.items():
        if p[3] is None:
            free[key(order[p[0]],p)]+=1
        elif i<p[3]:
            other=frame[p[3]]
            index,r,c,_=channel(table,order,p,other)
            assert not c and other[3]==i and abs(math.dist(p[2],other[2])-r)<1e-9
            pairs[index]+=1
    counts=[free[k+str(j)] for k in order for j in range(2 if k in 'AC' else 1)]
    counts.extend(pairs[i] for i,(_,_,_,c) in enumerate(table) if not c)
    labels={}
    if 'C' in order or 'A' in order:
        labels['net']=sum(p[1] for p in frame.values())-8*int('C' in order)
    if any(not row[3] for row in table):
        labels['pairs']=sum(pairs.values())
    return counts,labels


keys='added retries prior bound simultaneous births deaths switches bonds breaks shards history new_peer sourced old_rates'.split()
if sphere:
    keys+=['wall_first','wall_retry']
if shape:
    keys+=['bound_frames']
    if shape.axial:
        keys+=['separate','mixed_frames']


def inspect(root,reader,case,seed,layout,traces,ids,cache=True):
    name,_,n,_,source,start,last,_,active=layout
    path=root/name
    data,digest=frames(path,reader,n,start,last,cache=cache)
    stats=Counter()
    starts=[]
    limit=len(names(case,0))
    batches=int('add' in active)+int('more' in active)
    order=names(case,batches)
    table=rules(case,batches,case=='disabled' and 'last' in active)
    if source!='-':
        old,limit,prefix,_=traces[source][start]
        starts=list(prefix)
        for batch in range(len(starts)+1,batches+1):
            starts.append(limit)
            old,limit=place(old,limit,case,seed,start,batch,stats)
        assert old==data[start],(case,name,start,seed)
    traces[name]={}
    def merge(table):
        mode='counts' if table=='copy_numbers' else 'observables'
        return subprocess.check_output([reader,mode,
            *(path/f'DATA/{table}_time_{r}.dat' for r in range(n))])
    counts=merge('copy_numbers')
    obs=merge('observables')
    events=subprocess.check_output([reader,'changes','--ranks',str(n),path])
    rows=tables(counts.decode())
    observations=[]
    log=[]
    assert len(rows)==len(data)+1
    for t,frame in data.items():
        if shape:
            shape.check(frame,order,stats,case)
        if sphere:
            assert all(math.hypot(*p[2])<=6+1e-12 for p in frame.values()),(case,seed,name,t)
        if t>start:
            old=data[t-1]
            log.extend(changes(t,old,frame,table,order,stats))
            if case=='dynamic':
                births=frame.keys()-old.keys()
                deaths=old.keys()-frame.keys()
                assert deaths=={i for i,p in old.items() if p[0]==2}
                assert births==({limit} if old[0][3]==1 else set())
                stats['births']+=len(births)
                stats['deaths']+=len(deaths)
                limit+=len(births)
            else:
                assert frame.keys()==old.keys()
        fields,labels=expected(frame,table,order)
        stamp,*values=rows[t-start+1]
        assert clock(stamp)==t and list(map(int,values))==fields,(case,name,t,values,fields)
        if not observations:
            observations.append(['Time (s)',*sorted(labels)])
        if t or len(labels)==1:
            observations.append([stamp,*(str(labels[k]) for k in sorted(labels))])
        history=None
        if t>start or t==last:
            history=decode(path,t,n,case,order,frame,starts,limit,stats,ids,active)
        traces[name][t]=frame,limit,tuple(starts),history
    assert observations==tables(obs.decode()), (case,name,observations,tables(obs.decode()))
    assert events.decode().splitlines()==log,(case,name,events,log)
    for file,raw in [('counts.dat',counts),('observables.dat',obs),('changes.dat',events)]:
        if cache:
            (path/file).write_bytes(raw)
        else:
            assert (path/file).read_bytes()==raw,(path,file)
    return [case,seed,name,n,start,last,*(stats[k] for k in keys),digest,sha(counts),sha(obs),sha(events)]


def check(root,reader,output=None):
    rows=[]
    for case in cases:
        ids={}
        for seed in seeds:
            traces={}
            for layout in layouts:
                rows.append(inspect(root/case/str(seed),reader,case,seed,layout,traces,ids,cache=output is None))
            for left,right in peers.items():
                for t,data in traces[left].items():
                    other=traces[right][t]
                    assert data[:3]==other[:3],(case,seed,left,right,t)
                    # A restarted segment reprints its initial frame but
                    # need not write a new checkpoint at that step.
                    if data[3] is not None:
                        assert other[3] is not None
                        assert data[3]==other[3],('encounter history differs',case,seed,left,right,t)
            print(case,seed,'ok',flush=True)
    with ((output or root)/'additions.tsv').open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['variant','seed','case','ranks','first','last',*keys,
                         'frames_sha256','counts_sha256','observations_sha256','changes_sha256'])
        writer.writerows(rows)
    if shape:
        # These pairs have no state-switch channel. Surviving histories
        # use the rate fingerprint in the manifest and each rank shard.
        def total(key):
            return sum(row[6+keys.index(key)] for row in rows)
        if shape.axial:
            assert total('separate')>0
            assert (total('mixed_frames')>0)==(shape.mode=='axial_bulk')
        assert total('sourced')==total('switches')==0
        assert total('old_rates')==7*len(cases)*len(seeds)
        assert all(row[4]==row[5] and row[5] in (1,3,7)
                   for row in rows if row[6+keys.index('old_rates')])
        assert any(row[6+keys.index('history')] and row[6+keys.index('old_rates')] for row in rows)
        for key in ('prior','bound','simultaneous','bound_frames','new_peer'):
            assert total(key)>0,key
    if sphere:
        for key in ('prior','bound','simultaneous','wall_first','wall_retry'):
            assert sum(row[6+keys.index(key)] for row in rows)>0,key


if __name__=='__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
