"""Recompute file signatures and compare cross-format restart values."""
import csv
import io
import math
from pathlib import Path
import sys

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'pbs'))
from rigid_workers import scenarios
from point_workers import fingerprint, signature, layouts, restart

revision='b8b0c72e1b58d65a0a3da1613d46bc8046c03ed4'
fixed='84e0d5dcc3a2d6bd3bce5ac8aa791f7a0b0fe88e'
sources={318195:'rigid_release',318196:'rigid_edits',318197:'rigid_transfer',318198:'rigid_transit'}
prior={318199:(318142,'compartment_switch'),318200:(318075,'workers'),
       318202:(318188,'rigid_sequence'),318203:(318175,'assembly_observables'),
       318204:(318183,'assembly_observables'),318205:(318165,'state_release')}


def plan(edits):
    if edits:
        yield 'parent','serial','-',1,0
        yield 'first','mpi','parent',1,0
        for i,engine in enumerate(['rayon','local','hybrid','mpi','threaded']):
            yield f'edit{i}','serial','-',1,i+1
            yield f'stage{i}',engine,f'edit{i}',1,i+1
    changes=5 if edits else 0
    yield 'direct','serial','-',10,changes
    for e in ('rayon','mpi','local','hybrid'):
        yield 'full_'+e,e,'direct',10,changes
    cut=6 if edits else 3
    yield 'split','serial','-',cut,changes
    yield 'cut','local','split',cut,changes
    yield 'tail','serial','-',10,changes
    for e in ('hybrid','threaded','rayon'):
        yield 'tail_'+e,e,'tail',10,changes
    yield 'imported','serial','-',10,changes
    yield 'return','hybrid','imported',10,changes


def completed(root,n):
    job=root/f'{n}.bcm11'
    log=(job/'job.log').read_text()
    assert log.startswith('Testing '+(fixed if n>318202 else revision)+'\n')
    if n==318201:
        assert "NameError: name 'site' is not defined" in log and log.endswith('exit=1\n')
    else:
        assert log.endswith('exit=0\n'),n
    return job


def differences(path):
    a,b=[(path/part/restart).read_text().splitlines() for part in ('tail','imported')]
    assert a[0].split()[:2]==b[0].split()[:2] and len(a)==len(b)
    # The serial format stores free ranks and the bond list separately.
    # The rank of an occupied site is unused until release appends it.
    # Preserve the exact edge list and every free-site permutation.
    permutations=0
    if a[0].split()[1]=='44' and a[1].split()[1]=='7':
        _,_,_,n,_,_,edges,_,_=map(int,a[1].split())
        bound=[set() for _ in range(n)]
        for line in a[3+n:3+n+edges]:
            i,u,j,v=map(int,line.split())
            bound[i].add(u)
            bound[j].add(v)
        for i,occupied in enumerate(bound):
            k=4+n+edges+i
            if a[k]==b[k]:
                continue
            rows=[list(map(int,x[k].split())) for x in (a,b)]
            assert all(sorted(r)==list(range(len(r))) for r in rows)
            assert len(rows[0])==len(rows[1])
            def free(r):
                return [v for v in sorted(range(len(r)),key=r.__getitem__) if v not in occupied]
            assert occupied and free(rows[0])==free(rows[1]),(path,i,rows)
            permutations+=1
            b[k]=a[k]
    count=0
    maximum=0.
    for i,(x,y) in enumerate(zip(a[1:],b[1:]),1):
        if x==y:
            continue
        assert i>2 and len(x.split())==len(y.split()),(path,i)
        for left,right in zip(x.split(),y.split()):
            if left!=right:
                assert '.' in left+right or 'e' in left+right,(path,i,left,right)
                v,w=map(float,(left,right))
                delta=abs(v-w)
                assert math.isfinite(delta)
                maximum=max(maximum,delta)
                count+=1
    return count,maximum,permutations


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def data(root):
    yield ('job group family variant input schedule segments paired files contests '
           'population_edits fields max_abs bound_orders direct_sha256 observations_sha256 all_sha256').split()
    for n,group in sources.items():
        job=completed(root,n)
        rows=iter(read(job/'rigid_workers.tsv'))
        for scenario in scenarios(group):
            key=tuple(map(str,scenario))
            path=job/'-'.join(key)
            sets={}
            contests=updates=paired=compared=0
            edits=group=='rigid_edits'
            for part,engine,peer,step,changes in plan(edits):
                r=next(rows)
                assert tuple(r[k] for k in ('family','variant','input','schedule'))==key
                assert (r['part'],r['engine'],r['reference'])==(part,engine,peer)
                assert (int(r['step']),int(r['changes']))==(step,changes)
                assert tuple(int(r[k]) for k in ('ranks','threads','local'))==layouts[engine][1:]
                logs=(path/(part+'.log')).read_text().splitlines()
                for name,k in [('contest','contests'),('population_edits','population_edits')]:
                    assert sum(line.startswith(name+' ') for line in logs)==int(r[k])
                contests+=int(r['contests'])
                updates+=int(r['population_edits'])
                files=fingerprint(path/part)
                assert len(files)==int(r['files']) and signature(files)==r['full_sha256']
                assert files[restart]==r['restart_sha256']
                if peer!='-':
                    assert files==sets[peer]
                    compared+=len(files)
                    paired+=1
                sets[part]=files
            if edits:
                assert len({sets[f'edit{i}'][restart] for i in range(5)})==5
            assert sets['direct'][restart]==sets['tail'][restart]
            different={k for k in sets['tail'].keys()|sets['imported'].keys()
                       if sets['tail'].get(k)!=sets['imported'].get(k)}
            assert different<={restart},(path,different)
            yield [n,group,*scenario,len(sets),paired,compared,contests,updates,*differences(path),
                   sets['direct'][restart],sets['direct']['observables_time.dat'],
                   signature({k:signature(v) for k,v in sets.items()})]
        assert next(rows,None) is None
        print(n,group,'checked',flush=True)


def controls(root):
    completed(root,318201)
    yield ['job','baseline','table','entries','sha256']
    for n,(before,table) in prior.items():
        new=completed(root,n)/(table+'.tsv')
        old=root/f'{before}.bcm11'/new.name
        assert new.read_bytes()==old.read_bytes(),(n,before)
        from hashlib import sha256
        yield [n,before,table,len(read(new)),sha256(new.read_bytes()).hexdigest()]


def encode(rows):
    out=io.StringIO()
    csv.writer(out,delimiter='\t',lineterminator='\n').writerows(rows)
    return out.getvalue()


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    for name,collect in [('segments',data),('controls',controls)]:
        (Path(sys.argv[2])/(name+'.tsv')).write_text(encode(collect(Path(sys.argv[1]))))
