"""Independent population decisions, motion, ID allocations and sparse MPI snapshots."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from domain_states import layouts, seeds, clock, moved, sha, stream, tables

sphere = os.getenv('SPHERE', '0') == '1'
cases = ('extinct','renew','burst','parents','mix','shared','sparse')
layouts = layouts + (('thirds','3x1x1',3,1,'-',0,24,3),
                     ('split','1x3x1',3,1,'one',8,24,0))
simple = {'extinct','renew','burst'}
states = {'L':'A(x~L)', 'H':'A(x~H)', 'B':'B(x)'}


def config(case):
    if case in simple:
        return [('remove','B',None,1e10,'live',0)] + (
            [] if case=='extinct' else [('source',None,'B',75000 if case=='burst' else 1800,'live',0)])
    if case=='parents':
        return [('remove','H',None,1e10,'a',0),
                ('remove','B',None,1e10,'b',0),
                ('parent','L','B',1e10,'b',1.75)]
    rows = [('remove','B',None,2.2e6,'removed',0),
            ('remove','L',None,1.3e6,'removed',0),
            ('remove','H',None,6e5,'removed',0),
            ('parent','L','B',3e6,'children',1.75),
            ('parent','L','H',1.25e6,'children',1.35),
            ('parent','H','B',2.25e6,'children',1.6),
            ('source',None,'L',1800,'source',0),
            ('source',None,'B',4200,'source',0),
            ('switch','L','H',3.5e6,'edits',0),
            ('switch','H','L',2.1e6,'edits',0)]
    if case=='shared':
        return [(op,a,b,r,'total',d) for op,a,b,r,label,d in rows]
    return rows


def initial(case):
    names = ('' if case in simple else 'LLLLHHHH') + 'B'*7
    if sphere:
        return {i: (name, ((-1)**i*9.5, (i%6-2)*.5,(i-7)*.25)) for i,name in enumerate(names)}
    return {i: (name, ((-1)**i*9.8, (i%6-2)*2.,float(i-7))) for i,name in enumerate(names)}


def prepare(root,base):
    folder=root/'input'
    folder.mkdir()
    for k in 'AB':
        shutil.copy(base/f'{k}.mol',folder)
    for case in cases:
        points = initial(case)
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {states[name][0]} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
            for i,(name,(x,y,z)) in points.items()))
        copies = 'B:7' if case in simple else 'A:4(x~L),4(x~H)\nB:7'
        text = f'''start parameters
    nItr=25
    timeStep=0.1
    timeWrite=1
    trajWrite={5 if case=='sparse' else 1}
    restartWrite=8
    assocDissocWrite=true
    pdbWrite=8
end parameters
start boundaries
    WaterBox=[20,20,20]
end boundaries
start molecules
{copies}
end molecules
start reactions
'''
        if sphere:
            text = text.replace('WaterBox=[20,20,20]', 'isSphere=true\n    sphereR=10')
        for op,a,b,rate,label,radius in config(case):
            left,right=states.get(a,'NULL'),states.get(b,'NULL')
            if op=='parent':
                right=left+' + '+right
            text += f'    {left} -> {right}\n    rate={rate}\n'
            if radius:
                text += f'    creationRadius={radius}\n'
            text += f'    observeLabel={label}\n\n'
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str,row))+'\n' for row in layouts))
    for name,values in [('variants',cases),('seeds',seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))


def poisson(mean,u):
    total=0
    while mean>0:
        x=min(32.,mean)
        mean-=x
        draw=next(u)
        term=cdf=math.exp(-x)
        k=0
        while draw>cdf:
            k+=1
            term*=x/k
            cdf+=term
            assert k<256
        total+=k
    return total


def reference(case,seed):
    points=initial(case)
    initial_n=len(points)
    next_id=initial_n
    obs=Counter()
    totals=Counter()
    rules={k:[] for k in ['remove','parent','source','switch']}
    for op,a,b,rate,key,radius in config(case):
        rules[op].append((a,b,rate,key,radius))
        start=7 if (b or a)=='B' else 8
        obs.setdefault(key,0 if op=='switch' and b!='L' else start)
    result=[(points,obs.copy(),totals.copy(),next_id,set(),set())]
    for t in range(1,25):
        updated={}
        removed=set()
        children=[]
        for i,(name,xyz) in sorted(points.items()):
            for j,(a,_,rate,key,_) in enumerate(rules['remove']):
                if name==a and next(stream(seed,t,i,5,j)) < -math.expm1(-rate*1e-7):
                    removed.add(i)
                    obs[key]-=1
                    totals['remove']+=1
                    break
            if i in removed:
                continue
            for j,(a,b,rate,key,radius) in enumerate(rules['parent']):
                if name==a and next(stream(seed,t,i,6,j)) < -math.expm1(-rate*1e-7):
                    u=stream(seed,t,i,9,j)
                    for _ in range(1024):
                        phi=next(u)*math.tau
                        z=next(u)*2-1
                        r=math.sqrt(1-z*z)
                        axis=(math.cos(phi)*r,math.sin(phi)*r,z)
                        location=tuple(x+radius*d for x,d in zip(xyz,axis))
                        if (math.hypot(*location) if sphere else max(map(abs,location)))<=10:
                            break
                        totals['retry']+=1
                    else:
                        raise AssertionError('parent placement')
                    updated[i]=(name,xyz)
                    children.append((b,location))
                    obs[key]+=1
                    totals['parent']+=1
                    break
            if i in updated:
                continue
            for a,b,rate,key,_ in rules['switch']:
                if name==a and next(stream(seed,t,i,3)) < -math.expm1(-rate*1e-7):
                    updated[i]=(b,xyz)
                    obs[key]+=1
                    totals['switch']+=1
                    break
            else:
                updated[i]=(name,moved(seed,t,i,xyz,sphere))
        start=next_id
        for child in children:
            updated[next_id]=child
            next_id+=1
        for j,(_,b,rate,key,_) in enumerate(rules['source']):
            volume=4*math.pi*10**3/3 if sphere else 8000
            n=poisson(0.6022*volume*rate*1e-7,stream(seed,t,0,7,j))
            obs[key]+=n
            totals['source']+=n
            for _ in range(n):
                u=stream(seed,t,next_id,8,j)
                while True:
                    point=tuple(20*next(u)-10 for _ in range(3))
                    if not sphere or math.hypot(*point)<=10:
                        break
                    totals['source_retry']+=1
                updated[next_id]=(b,point)
                next_id+=1
        points=updated
        assert len(points)==next_id-totals['remove']
        result.append((points,obs.copy(),totals.copy(),next_id,set(range(start,next_id)),removed))
    return result


def identity(case,name):
    return (int(case not in simple and name=='B'),int(name=='H'))


def shard(folder,t,n,case,control):
    frame,counts,_,next_id,_,_=control
    source=folder/f'restart-{t}'
    header=(source/'manifest').read_text().splitlines()[0].split()
    assert header[0]=='NRDM4' and list(map(int,header[4:]))==[n,next_id,len(frame)]
    seen=set()
    sums=[0]*len(counts)
    negative=empty=0
    for rank in range(n):
        data=(source/f'rank-{rank}.bin').read_bytes()
        assert data[:5]==b'NRDS\x04'
        offset=5

        def read(fmt):
            nonlocal offset
            values=struct.unpack_from('<'+fmt,data,offset)
            offset+=struct.calcsize('<'+fmt)
            return values
        _,step,_,team,owner,allocated,live,cols=read('8Q')
        assert (step,team,owner,allocated,live,cols)==(t,n,rank,next_id,len(frame),len(counts))
        for k,v in enumerate(read('q'*cols)):
            sums[k]+=v
            negative+=int(v<0)
        empty+=int(offset==len(data))
        while offset<len(data):
            if case not in simple:
                assert read('Q')==(0,)
            assert read('Q')==(1,)
            i,kind,x,y,z=read('QQddd')
            state=0 if case in simple else read('Q')[0]
            assert i not in seen
            seen.add(i)
            name,xyz=frame[i]
            assert (kind,state)==identity(case,name)
            assert math.dist((x,y,z),xyz)<1e-11
            assert read('Q')==(0,)
        assert offset==len(data)
    assert seen==set(frame) and sums==[counts[k] for k in sorted(counts)]
    return negative,empty


def ids(raw):
    return [] if raw=='-' else list(map(int,raw.split(',')))


def inspect(folder,reader,case,layout,control):
    label,_,n,_,_,start,end,_=layout
    def merge(table):
        cmd='observables' if table=='observables' else 'counts'
        return subprocess.check_output([reader,cmd,
                                       *(folder/f'DATA/{table}_time_{i}.dat' for i in range(n))])
    counts=merge('copy_numbers')
    observations=merge('observables')
    ranks=['--ranks',str(n)]
    positions=subprocess.check_output([reader,'domains',*ranks,folder])
    centers=subprocess.check_output([reader,'centers',*ranks,folder/'PDB'])
    assert subprocess.check_output([reader,'changes',*ranks,folder])==b''
    for key,raw in [('counts.dat',counts),('observables.dat',observations),('merged.tsv',positions),('centers.csv',centers)]:
        (folder/key).write_bytes(raw)
    totals=control[end][2]-control[start][2]
    poses = {}
    for r in csv.DictReader(positions.decode().splitlines(),delimiter='\t'):
        t,i=int(r['step']),int(r['id'])
        assert (t,i) not in poses and r['partner']=='-'
        poses[t,i]=(int(r['kind']),int(r.get('state',0)),tuple(float(r[k]) for k in 'xyz'))
    cif = {}
    for r in csv.DictReader(centers.decode().splitlines()):
        t,i=int(r['iteration']),int(r['id'])
        assert (t,i) not in cif
        cif[t,i]=r['type'],tuple(float(r[k])-10 for k in 'xyz')
    created=Counter()
    removed=Counter()
    steps=range(start,end+1)
    for rank in range(n):
        def rows(table):
            with (folder/f'{table}-{rank}.tsv').open() as f:
                return list(csv.DictReader(f,delimiter='\t'))
        events=rows('events')
        assert [int(row['step']) for row in events]==list(steps)
        for r in events:
            t=int(r['step'])
            assert int(r['allocated'])==control[t][3]
            created.update((t,i) for i in ids(r['created_ids']))
            removed.update((t,i) for i in ids(r['removed_ids']))
        traffic,exchange=rows('traffic'),rows('exchange')
        assert len(traffic)==len(exchange)==end-start
        for a,b in zip(traffic,exchange):
            rounds=2+(n-1).bit_length()+2*int(case not in simple)
            assert a['step']==b['step'] and int(a['rounds'])==rounds
            assert a['flags']==b['allgather_calls']=='0'
            assert int(b['alltoall_calls'])==2*rounds
            totals['routes']+=rounds
            totals['messages']+=int(a['messages'])
    assert created==Counter((t,i) for t in steps if t>start for i in control[t][4])
    assert removed==Counter((t,i) for t in steps if t>start for i in control[t][5])
    labels=sorted(control[0][1])
    expected=[['Time (s)',*labels]]
    names='B' if case in simple else 'LHB'
    rows=tables(counts.decode())
    assert rows[0]==['Time (s)',*(states[k] for k in names)] and len(rows)==len(steps)+1
    error=0.
    for t in steps:
        frame,obs,*_=control[t]
        stamp,*fields=rows[t-start+1]
        sizes=Counter(k for k,xyz in frame.values())
        assert clock(stamp)==t and list(map(int,fields))==[sizes[k] for k in names]
        if t or len(labels)==1:
            expected.append([stamp,*[str(obs[k]) for k in labels]])
        if t==start or t==end or case!='sparse' or t%5==0:
            for i,(name,xyz) in frame.items():
                kind,state,pose=poses.pop((t,i))
                assert (kind,state)==identity(case,name)
                if sphere:
                    assert math.hypot(*pose)<=10+1e-12
                error=max(error,math.dist(xyz,pose))
                totals['points']+=1
        if t==start or t==end or t%8==0:
            for i,(name,xyz) in frame.items():
                kind,pose=cif.pop((t,i))
                assert kind==states[name][0] and math.dist(xyz,pose)<0.00087
        if t==end or (t!=start and t%8==0):
            negative,empty=shard(folder,t,n,case,control[t])
            totals.update(negative=negative,empty=empty,shards=n)
    assert not poses and not cif and error<1e-11
    assert tables(observations.decode())==expected
    return [case,folder.parent.name,label,n,start,end,*(totals[k] for k in keys),error,
            sha(positions),sha(counts),sha(observations),sha(centers)]


keys='source parent remove switch retry points shards empty negative routes messages'.split()
if sphere:
    keys.append('source_retry')


def check(root,reader):
    out=[]
    same={}
    for case in cases:
        for seed in seeds:
            control=reference(case,seed)
            for layout in layouts:
                label=layout[0]
                folder=root/case/str(seed)/label
                row=inspect(folder,reader,case,layout,control)
                if case in ('mix','sparse','shared'):
                    assert same.setdefault((label,seed),row[-3::2])==row[-3::2]
                out.append(row)
            print(case,seed,'ok',flush=True)
    with (root/'population.tsv').open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['variant','seed','case','ranks','first','last',*keys,'max_error',
                         'frames_sha256','counts_sha256','observations_sha256','centers_sha256'])
        writer.writerows(out)


if __name__=='__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
