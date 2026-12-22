"""Check removal before capture, release removal, surviving IDs and rollback."""
from collections import Counter
import csv
import math
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from domain_coupled import frames, release_draw
from domain_states import clock, layouts, seeds, sha, stream, tables

cases=('lower','upper','free','blocked','mixed','shared','sparse')
dense={'mixed','shared','sparse'}
layouts=layouts + (('thirds','3x1x1',3,1,'-',0,24,3),
                   ('bound','1x3x1',3,1,'-',0,1,0),
                   ('after','4x1x1',4,1,'bound',1,24,4))


def config(name):
    if name in dense:
        # lower endpoint state, removed kind, free rate and release chance.
        return [(0,0,5e5,.22),(1,1,3e5,.34)]
    return [(0,int(name=='upper'),1e10 if name=='free' else 0,1.)]


def prepare(root,base):
    folder=root/'input'
    folder.mkdir()
    for k in 'ABC':
        shutil.copy(base/f'{k}.mol',folder)
    for case in cases:
        n=4 if case in dense else 1
        copies='A:2(x~L),2(x~H)\nB:4' if n==4 else 'A:1(x~L)\nB:1'
        coords=[(c,-.5 if c=='A' else .5,10*i-5*(n-1),0) for c in 'AB' for i in range(n)]
        if case=='blocked':
            copies+='\nC:1(x~P)'
            coords.append(('C',.75,0,0))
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
    bondedComplexWrite=1
end parameters
start boundaries
    WaterBox=[60,60,60]
end boundaries
start molecules
{copies}
end molecules
start reactions
'''
        for state,kind,rate,chance in config(case):
            a,b=f'A(x~{"LH"[state]})','B(x)'
            left,right=(a,b) if state else (b,a)
            product=left[:-1]+'!1).'+right[:-1]+'!1)'
            text+=f'''    {left} + {right} <-> {product}
    onRate3Dka=1e7
    offRatekb={(1-chance)*1e10:.0f}
    kcat={chance*1e10:.0f}
    coupledRxnLabel=death{state}
    sigma=1
    observeLabel={'total' if case=='shared' else 'pairs'}

    {(a,b)[kind]} -> NULL
    rate={rate}
    rxnLabel=death{state}
    observeLabel={'total' if case=='shared' else 'remaining'}

'''
        if case=='blocked':
            text+='''    C(x~P) + A(x~H) <-> C(x~P!1).A(x~H!1)
    onRate3Dka=200
    offRatekb=0
    kcat=1e10
    coupledRxnLabel=activate
    sigma=1

    C(x~P) -> C(x~Q)
    rate=1e10
    rxnLabel=activate

    B(x) + C(x~Q) <-> B(x!1).C(x~Q!1)
    onRate3Dka=20
    offRatekb=0
    sigma=80

'''
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str,row))+'\n' for row in layouts))
    for name,values in [('variants',cases),('seeds',seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))


def decode(folder,t,n,frame,allocated,expected,rates=None):
    path=folder/f'restart-{t}'
    header=(path/'manifest').read_text().splitlines()[0].split()
    version=5 if rates else 4
    assert header[0]==f'NRDM{version}'
    if rates:
        assert list(map(int,header[1:]))==[rates[0],t,rates[1],n,rates[2],allocated,len(frame)]
    else:
        assert list(map(int,header[4:]))==[n,allocated,len(frame)]
    seen=set()
    total=negative=history=0
    for rank in range(n):
        data=(path/f'rank-{rank}.bin').read_bytes()
        assert data[:5]==b'NRDS'+bytes([version])
        offset=5

        def get(fmt):
            nonlocal offset
            out=struct.unpack_from('<'+fmt,data,offset)
            offset+=struct.calcsize('<'+fmt)
            return out
        ident,step,seed,team,owner=get('5Q')
        if rates:
            assert (ident,seed,*get('Q'))==rates
        limit,live,cols,count=get('3Qq')
        assert (step,team,owner,limit,live,cols)==(t,n,rank,allocated,len(frame),1)
        total+=count
        negative+=int(count<0)
        while offset<len(data):
            tag,m=get('QQ')
            assert tag==0 and m in (1,2)
            ids=[]
            for _ in range(m):
                i,k,x,y,z,state=get('QQdddQ')
                assert i not in seen and frame[i][:3]==(k,state,(x,y,z))
                seen.add(i)
                ids.append(i)
            for i in ids:
                assert frame[i][3]==(None if m==1 else ids[1-ids.index(i)])
            for _ in range(get('Q')[0]):
                j,d,w,state=get('QddQ')
                assert m==1 and frame[j][1]==state and d>0 and w>0
                history+=1
        assert offset==len(data)
    assert seen==set(frame) and total==expected
    return negative,history


def inspect(folder,reader,case,seed,layout,reference,*,edit=None,prefix=None):
    label,_,n,_,_,start,last,_=layout
    data,digest=frames(folder,reader,n,start,last)
    if reference is None:
        assert case!='sparse'
        reference=data
    for t,row in data.items():
        assert row==({} if case=='sparse' and t not in (start,last) and t%5 else reference[t])
    limits=8 if edit else len(reference[0])
    m=4 if case in dense else 1
    shared=case=='shared'
    rules=edit or config(case)
    declared=Counter()
    cross=Counter()
    for rank in range(n):
        with (folder/f'events-{rank}.tsv').open("r") as f:
            for row in csv.DictReader(f,delimiter='\t'):
                assert int(row['allocated'])==limits and row['created_ids']=='-'
                t=int(row['step'])
                if row['removed_ids']!='-':
                    declared.update((t,int(i)) for i in row['removed_ids'].split(','))
                cross[t]+=int(row['cross'])
    totals=Counter()
    totals['cross']=sum(cross.values())
    def merge(table):
        if reader is None:
            return (folder/("counts.dat" if table=="copy_numbers" else "observables.dat")).read_bytes()
        return subprocess.check_output([reader,'counts' if table=='copy_numbers' else 'observables',
                                        *(folder/f'DATA/{table}_time_{r}.dat' for r in range(n))])
    counts=merge('copy_numbers')
    obs=merge('observables')
    records=tables(counts.decode())
    assert len(records)==len(data)+1 and records[0][:4]==['Time (s)','A(x~L)','A(x~H)','B(x)']
    events=[]
    expected=[['Time (s)','total'] if shared else ['Time (s)','pairs','remaining']]
    for t in range(start,last+1):
        frame=reference[t]
        free=[0,0,0]
        bonded=[0]*len(rules)
        for i,(kind,state,xyz,partner) in frame.items():
            assert kind==int(i>=m)+int(i>=2*m)
            if kind==2:
                assert case=='blocked' and state==int(t>0) and partner is None
                continue
            if partner is None:
                free[2 if kind else state]+=1
            elif kind==0:
                assert m<=partner<2*m and abs(math.dist(xyz,frame[partner][2])-1)<1e-9
                bonded[state]+=1
        if case=='blocked':
            assert len(frame)==3 and sum(bonded)==int(t>0)
            free+=[int(t==0),int(t>0)]
            bonded+=[0,0]
        stamp,*values=records[t-start+1]
        assert clock(stamp)==t and list(map(int,values))==free+bonded
        delta=len(frame)-limits
        if shared:
            expected.append([stamp,str(sum(bonded)+delta)])
        elif t:
            expected.append([stamp,str(sum(bonded)),str(m+delta)])
        if t==last or (t!=start and (t%8==0 or prefix)):
            negative,history=decode(folder,t,n,frame,limits,delta if shared else m+delta,
                                    prefix(t) if prefix else None)
            totals.update(shards=n,negative=negative,history=history)
        if t==start:
            continue
        before=reference[t-1]
        removed=set()
        assert frame.keys()<=before.keys()
        for i,(kind,state,xyz,partner) in before.items():
            if partner is None:
                for idx,(source,what,rate,_) in enumerate(rules):
                    if kind==what and (what==1 or state==source):
                        if next(stream(seed,t,i,5,idx)) < -math.expm1(-rate*1e-7):
                            removed.add(i)
                            totals['free']+=1
            elif kind==0:
                src,what,_,chance=rules[state]
                if case=='blocked':
                    assert frame[i][3]==partner
                    totals['restored']+=1
                    continue
                if release_draw(seed,t,i,partner)<chance:
                    victim=partner if what else i
                    removed.add(victim)
                    totals['upper' if what else 'lower']+=1
                for k in (i,partner):
                    if k in frame:
                        assert frame[k][3] is None and frame[k][:3]==before[k][:3]
        assert before.keys()-frame.keys()==removed
        for i in removed:
            assert declared.pop((t,i))==1
        for action in ('BOND','BREAK'):
            for i in range(m):
                prior=before.get(i)
                post=frame.get(i)
                p=prior[3] if prior else None
                q=post[3] if post else None
                if p==q or (action=='BOND')!=(p is None):
                    continue
                j=q if p is None else p
                ends=f'A,{i},0,B,{j},0' if prior[1] else f'B,{j},0,A,{i},0'
                events.append(f'ITR:{t},{action},{ends}')
                totals['breaks' if p is not None else 'bonds']+=1
                if case=='sparse' and t!=last and t%5:
                    totals['unsampled']+=1
    assert not declared
    assert tables(obs.decode())==expected
    changes=((folder/'changes.dat').read_bytes() if reader is None else
             subprocess.check_output([reader,'changes','--ranks',str(n),folder]))
    assert changes.decode().splitlines()==events
    if reader is not None:
        for name,raw in [('changes.dat',changes),('counts.dat',counts),('observables.dat',obs)]:
            (folder/name).write_bytes(raw)
    return [case,seed,label,n,start,last,*(totals[k] for k in keys),digest,sha(counts),sha(obs),sha(changes)],reference


keys='free lower upper restored bonds breaks cross unsampled shards history negative'.split()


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
    with (root/'death.tsv').open('w') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(['variant','seed','case','ranks','first','last',*keys,
                         'frames_sha256','counts_sha256','observations_sha256','changes_sha256'])
        writer.writerows(out)


if __name__=='__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
