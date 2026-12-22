"""Recompute encounter survival and direction across ordered spatial edits."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from domain_contact import encounter
from domain_coupled import frames
from domain_states import seeds, sha, stream, clock, tables

# Seed 5 exercises an early reverse as well as an early forward change.
# Keep the complete first three seeds for comparison to the original runs.
seeds=(*seeds,5)
cases=('plain','labeled','forward','reverse','dynamic')
parent=os.environ.get('POINT_RATES')
if parent:
    assert parent in ('bound','free')
    seeds=(*seeds,2,7,123,19)
    cases=('dynamic',)
population={'':(4e6,2e6),'back':(4e6,2e6),'fast':(1e11,0),'next':(2e6,7e6),'stop':(0,1e11)}
switches={'forward','reverse'}
typed=switches|{'labeled'}
# Name, grid, ranks, workers, prefix run, first step, last step, rebalance, edit list.
layouts=(
    ('one','1x1x1',1,1,'-',0,12,0,''),
    ('four','2x2x1',4,1,'-',0,12,3,''),
    ('now','1x1x2',2,2,'four',1,1,0,'fast'),
    ('changed','4x1x1',4,1,'one',1,12,0,'fast'),
    ('split','1x3x1',3,1,'now',1,12,4,'fast'),
    ('back','2x1x1',2,2,'four',1,12,2,'fast+back'),
    ('revert','1x1x1',1,1,'now',1,12,0,'fast+back'),
    ('still','1x1x3',3,1,'now',1,1,0,'fast+next'),
    ('instant','1x2x1',2,2,'still',1,12,2,'fast+next'),
    ('early','1x2x2',4,1,'one',1,12,0,'fast+next'),
    ('later','2x1x1',2,2,'split',6,12,3,'fast+next'),
    ('six','2x2x1',4,1,'changed',6,6,0,'fast+next'),
    ('twice','1x1x1',1,1,'six',6,12,0,'fast+next'),
    ('stop','1x1x2',2,2,'one',1,1,0,'stop'),
    ('constant','2x1x2',4,1,'stop',1,12,0,'stop'),
    ('direct','1x1x1',1,1,'four',1,12,0,'stop'),
    ('resume','1x1x3',3,1,'instant',4,12,2,'fast+next+long'),
    ('extra','1x1x1',1,1,'instant',12,15,0,'fast+next+long'),
    ('reopen','2x2x1',4,1,'four',1,12,3,'stop+back'),
    ('paused','1x1x2',2,2,'stop',1,12,2,'stop+back'),
    ('again','1x1x1',1,1,'paused',2,12,0,'stop+back+back'),
    ('fresh','3x1x1',3,1,'reopen',4,12,3,'stop+back+fast'),
    ('fresh2','1x1x2',2,2,'paused',4,12,2,'stop+back+fast'),
)
peers={'four':'one','split':'changed','back':'one','revert':'one','instant':'early',
       'twice':'later','direct':'constant','resume':'instant','paused':'reopen','again':'reopen','fresh2':'fresh'}


def rates(name,case):
    ka,kb,reverse={'':(250,2e6,190),'fast':(95,7e6,370),'next':(400,9e6,50),
                   'back':(250,2e6,190),'stop':(250,0,0)}[name]
    if name=='next' and case not in switches:
        kd=40*math.pi
        ka=50*kd/(0.602214076*kd-50)
        kb=3e6*ka*0.602214706/50
    return (ka,reverse) if case in switches else (ka,kb)


def prepare(root,base):
    folder=root/'input'
    folder.mkdir()
    for name in ('A','B'):
        shutil.copy(base/f'{name}.mol',folder)
    for name in ('D','E'):
        (folder/f'{name}.mol').write_text((base/'B.mol').read_text().replace('Name = B','Name = '+name))
    for case in cases:
        if case in typed:
            state='H' if case=='reverse' else 'L'
            names='AB'
            copies=f'A:1(x~{state})\nB:1'
            lhs='A(x~L) + B(x)'
            rhs='A(x~H) + B(x)' if case in switches else 'A(x~L!1).B(x!1)'
        else:
            names='BDE' if case=='dynamic' else 'BD'
            copies='\n'.join(name+':1' for name in names)
            lhs='B(x) + D(x)'
            rhs='B(x!1).D(x!1)'
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {name} {i+1:5}    {x:8.3f}{0:8.3f}{0:8.3f}\n'
            for i,(name,x) in enumerate(zip(names,(-.5,.5,7.)))))
        def rule(name):
            if name=='next' and case not in switches:
                return f'{lhs} <-> {rhs}\nonRate3Dmacro=50\noffRatemacro=3e6\n'
            on,off=rates(name,case)
            return f'''{lhs} <-> {rhs}
onRate3Dka={on}
offRatekb={off}
'''
        text=f'''start parameters
nItr=13
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
end parameters
start boundaries
WaterBox=[40,40,40]
end boundaries
start molecules
{copies}
end molecules
start reactions
{rule('')}sigma=1
observeLabel=net

'''
        if parent and os.environ.get('SPHERE')=='1':
            text=text.replace('WaterBox=[40,40,40]','isSphere=true\nsphereR=20')
        if case=='dynamic':
            source='B(x)' if parent=='free' else 'B(x!*).D(x!*)'
            creation=f'{source} -> {source} + E(x)'
            text+=f'''{creation}
rate=4e6
creationRadius=1.75

E(x) -> NULL
rate=2e6

'''
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
        for file in ('fast','next','stop','back'):
            changes=rule(file)
            if parent:
                birth,death=population[file]
                changes+=f'E(x) -> NULL\nrate={death}\n{creation}\nrate={birth}\n'
            (folder/f'{case}-{file}.inp').write_text('start reactions\n'+changes+'end reactions\n')
        (folder/f'{case}-long.inp').write_text('start parameters\nnItr=16\nend parameters\n')
    for name,values in [('variants',cases),('seeds',seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))
    (folder/'layouts').write_text(''.join(' '.join(map(str,row)).rstrip()+'\n' for row in layouts))


def update(seed,t,old,frame,case,rateset,history,total,source=parent):
    on,off=rates(rateset,case)
    switching=case in switches
    pairs=old[0][3] is not None
    state=old[0][1]
    if case=='dynamic':
        birth,death=population[rateset if source else '']
        created=len(frame.keys()-old.keys())
        eligible=pairs==(source!='free')
        assert created==int(eligible and next(stream(seed,t,0,6))<-math.expm1(-birth*1e-7))
        removed={i for i in old if i>=2 and next(stream(seed,t,i,5))<-math.expm1(-death*1e-7)}
        assert removed==old.keys()-frame.keys()
        total['births']+=created
        total['deaths']+=len(removed)
        if created and source:
            child,=frame.keys()-old.keys()
            assert frame[child][0]==2 and frame[child][3] is None
            assert math.isclose(math.dist(frame[child][2],old[0][2]),1.75,abs_tol=1e-12)
            if not pairs:
                assert frame[0]==old[0]
                return None
    if pairs:
        assert not switching and history is None
        released=next(stream(seed,t,0,1,1))<-math.expm1(-off*1e-7)
        assert released==(frame[0][3] is None)
        total['breaks']+=int(released)
        return None
    r=math.dist(old[0][2],old[1][2])
    k=off if state else on
    event=encounter(r,state,history,k) if k else None
    if event and history is not None:
        total['weighted']+=1
    chosen=event is not None and next(stream(seed,t,0,0,1))<event[2]
    if switching:
        assert frame[0][1]==(1-state if chosen else state)
        assert frame[0][3] is None
        total['switches']+=int(chosen)
        if frame[0][1] and not off:
            return None
    else:
        assert chosen==(frame[0][3]==1)
        total['bonds']+=int(chosen)
        if chosen:
            return None
    return event


def decode(path,t,n,frame,limit,case,seed,history,total,ids,active,prior):
    folder=path/f'restart-{t}'
    tag,ident,step,init,ranks,*extra=(folder/'manifest').read_text().splitlines()[0].split()
    assert list(map(int,(step,init,ranks)))==[t,seed,n]
    assert ids.setdefault(active,ident)==ident and len(set(ids.values()))==len(ids)
    dynamic=case=='dynamic'
    stateful=case in typed
    counters=[frame[0][1]-int(case=='reverse')] if case in switches else []
    version=5 if active else {'plain':1,'labeled':2,'dynamic':4}.get(case,3)
    assert tag==f'NRDM{version}'
    header=([int(ids[prior])] if active else [])+([limit,len(frame)] if dynamic else [])
    assert list(map(int,extra))==header
    seen=set()
    sums=[0]*len(counters)
    found=0
    for rank in range(n):
        data=(folder/f'rank-{rank}.bin').read_bytes()
        assert data[:5]==b'NRDS'+bytes([version])
        offset=5

        def read(fmt):
            nonlocal offset
            values=struct.unpack_from('<'+fmt,data,offset)
            offset+=struct.calcsize('<'+fmt)
            return values
        assert read('5Q')==(int(ident),t,seed,n,rank)
        assert list(read('Q'*len(header)))==header
        if version>=2:
            assert read('Q')[0]==len(counters)
            for i,c in enumerate(read('q'*len(counters))):
                sums[i]+=c
        while offset<len(data):
            m,=read('Q')
            assert (m==0)==stateful
            if stateful:
                m,=read('Q')
            sourced=m==0
            if sourced:
                m,=read('Q')
            assert m in (1,2)
            group=[]
            for _ in range(m):
                i,k,x,y,z=read('QQddd')
                state=read('Q')[0] if stateful else 0
                assert i not in seen and frame[i][:3]==(k,state,(x,y,z))
                group.append(i)
                seen.add(i)
            for i in group:
                assert frame[i][3]==(None if m==1 else group[1-group.index(i)])
            for _ in range(read('Q')[0]):
                j,d,w=read('Qdd')
                assert j==1 and group==[0]
                if stateful:
                    assert read('Q')[0]==0
                src=read('Q')[0] if sourced else 0
                distance,weight,_,old=history
                assert src==(old+1 if old!=frame[0][1] else 0)
                assert math.isclose(d,distance,rel_tol=1e-12)
                err=abs(w-weight)
                total['error']=max(total['error'],err)
                assert math.isclose(w,weight,rel_tol=1e-9,abs_tol=1e-12),(w,weight)
                total['sourced']+=int(sourced)
                total['history']+=1
                total['previous']+=int(prior!=active)
                found+=1
        total['shards']+=1
        assert offset==len(data)
    assert sums==counters and seen==frame.keys() and found==int(history is not None)


keys='bonds breaks switches births deaths shards history weighted sourced previous retired error'.split()


def inspect(root,reader,case,seed,layout,traces,ids,source_kind=parent):
    label,_,n,_,source,first,last,_,edits=layout
    path=root/label
    data,digest=frames(path,reader,n,first,last)
    active=edits.removesuffix('+long')
    selected=active.split('+')[-1]
    total=Counter()
    previous=None
    if source=='-':
        history=None
        limit=3 if case=='dynamic' else 2
        prior=''
    else:
        previous,limit,history,prior=traces[source][first]
        assert previous==data[first]
        ed=next(row[-1] for row in layouts if row[0]==source)
        assert active.startswith(ed)
        if case in switches and 'stop' in active[len(ed):] and previous[0][1]:
            total['retired']+=int(history is not None)
            history=None
    trace={}
    def merge(name):
        mode='counts' if name=='copy_numbers' else 'observables'
        return subprocess.check_output([reader,mode,
                                       *(path/f'DATA/{name}_time_{r}.dat' for r in range(n))])
    if reader is None:
        counts,obs,changes=[(path/(name+'.dat')).read_bytes() for name in ('counts','observables','changes')]
    else:
        counts=merge('copy_numbers')
        obs=merge('observables')
        changes=subprocess.check_output([reader,'changes','--ranks',str(n),path])
    rows=tables(counts.decode())
    observations=[['Time (s)','net']]
    events=[]
    assert len(rows)==len(data)+1
    for t,frame in data.items():
        assert frame[0][0]==0 and frame[1][:2]==(1,0)
        assert frame[1][3]==(0 if frame[0][3]==1 else None)
        if t>first:
            history=update(seed,t,previous,frame,case,selected,history,total,source_kind)
            created=frame.keys()-previous.keys()
            assert created==set(range(limit,limit+len(created)))
            limit+=len(created)
            prior=active
            if frame[0][3]!=previous[0][3]:
                action='BOND' if frame[0][3]==1 else 'BREAK'
                kind='AB' if case in typed else 'BD'
                events.append(f'ITR:{t},{action},{kind[0]},0,0,{kind[1]},1,0')
        trace[t]=(frame,limit,history,prior)
        if t==last or t>first:
            decode(path,t,n,frame,limit,case,seed,history,total,ids,active,prior)
        stamp,*values=rows[t-first+1]
        bonded=int(frame[0][3]==1)
        state=frame[0][1]
        free=1-bonded
        expected=[free-state,state,free] if case in typed else [free,free]
        if case=='dynamic':
            expected.append(len(frame)-2)
        if case not in switches:
            expected.append(bonded)
        assert clock(stamp)==t and list(map(int,values))==expected
        net=state-int(case=='reverse') if case in switches else bonded
        observations.append([stamp,str(net)])
        previous=frame
    assert observations==tables(obs.decode())
    assert events==changes.decode().splitlines()
    if reader is not None:
        for name,raw in [('counts.dat',counts),('observables.dat',obs),('changes.dat',changes)]:
            (path/name).write_bytes(raw)
    traces[label]=trace
    return [case,seed,label,n,first,last,*(total[k] for k in keys),digest,sha(counts),sha(obs),sha(changes)]


def check(root,reader):
    rows=[]
    for case in cases:
        ids={}
        for seed in seeds:
            traces={}
            for layout in layouts:
                rows.append(inspect(root/case/str(seed),reader,case,seed,layout,traces,ids))
            for left,right in peers.items():
                for t,frame in traces[left].items():
                    assert frame[:3]==traces[right][t][:3],(left,right,t)
            print(case,seed,'ok',flush=True)
    with (root/'rates.tsv').open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['variant','seed','case','ranks','first','last',*keys,
                         'frames_sha256','counts_sha256','observations_sha256','changes_sha256'])
        writer.writerows(rows)


if __name__=='__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
