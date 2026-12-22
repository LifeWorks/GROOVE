"""Recheck point-batch evidence without requiring a simulator build."""
import csv
import hashlib
import itertools
import re

labels = 'base parallel rate add change more last direct all staged restart first batch split pause later twice final'.split()
ranks = (1,4,2,3,1,4,2,1,4,3,2,4,1,3,2,1,4,2)
intervals = [(0,10)]*2 + [(1,1)]*5 + [(1,10)]*3 + [(5,10),(3,8),(3,3),(3,8),
                                                      (7,7),(7,10),(7,10),(9,10)]
layouts = dict(zip(labels,zip(ranks,intervals)))
peers = {'parallel':'base','all':'direct','staged':'direct','split':'first','twice':'later'}
files = [('merged.tsv','frames'),('counts.dat','counts'),
         ('observables.dat','observations'),('changes.dat','changes')]
orders = ('rate-first','add-first')
keys = ('case','seed','order')
cases = set(itertools.product(('history','release'),('1','2','7','123'),orders))
ref = 'cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def hashes(here):
    expected = dict(line.split()[::-1] for line in (here/'tables.sha256').read_text().splitlines())
    assert expected=={p.name:sha(p) for p in here.glob('*.tsv')}


def completed(root,n,rev,*,exit_code=0,tests=None,reason=None,reference=False):
    job=root/f'{n}.bcm11'
    log=(job/'job.log').read_text()
    assert log.startswith('Testing '+rev+'\n') and log.endswith(f'exit={exit_code}\n'),n
    if reason:
        assert reason in log
    if tests:
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==tests
    if reference:
        assert sha(job/'cpp')==ref
    return job


def verify_shards(job,mode,r):
    path = job/r['variant']/r['seed']/r['case']
    for file,key in files:
        assert sha(path/file)==r[key+'_sha256'],path/file
    assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
    axial=mode.startswith('axial')
    size=(48,4,4) if axial else (12,12,8)
    offset=(.125 if r['variant']=='near_y' else 0.,.125 if r['variant']=='near_z' else 0.)
    constrained={'flat':'BDUGE','combined':'BGE','axial':'BDUGE','axial_bulk':'BDGE'}[mode]
    bodies={}
    for p in read(path/'merged.tsv'):
        t,i=int(p['step']),int(p['id'])
        kind='BDUGE'[int(p['kind'])]
        xyz=tuple(float(p[k]) for k in 'xyz')
        assert all(abs(x)<=side/2+1e-12 for x,side in zip(xyz,size))
        if kind in constrained:
            if axial:
                assert xyz[1:]==(offset if i<2 else (0.,0.))
            else:
                assert xyz[2]==-4
        assert (t,i) not in bodies
        bodies[t,i]=kind,xyz,p['partner']
    assert bodies
    bound=mixed=0
    for (t,i),(kind,xyz,other) in bodies.items():
        if other=='-':
            continue
        j=int(other)
        peer,pose,back=bodies[t,j]
        assert i!=j and int(back)==i and pose!=xyz
        if i<j and j>=2:
            bound+=1
        if axial:
            if kind in constrained and peer in constrained:
                assert xyz[1:]==pose[1:]
            elif i<j:
                mixed+=1
    assert bound==int(r['bound_frames'])
    if axial:
        assert mixed==int(r['mixed_frames'])


def domain(rows,mode,expected,saved,job=None):
    axial=mode.startswith('axial')
    variants=['fast','slow']+(['near_y','near_z'] if axial else [])
    seeds=['1','17','832','5']+(['2','3','7','123'] if mode=='combined' else [])
    want=set(itertools.product(variants,seeds,labels))
    a,b=(11,6) if axial else (16,8)
    increments={'add':a,'more':b,'direct':a+b,'all':a+b,'first':a,'batch':a,'pause':b,'later':b}
    groups={}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        start,end=int(r['first']),int(r['last'])
        assert layouts[k]==(int(r['ranks']),(start,end))
        assert int(r['shards'])==max(1,end-start)*int(r['ranks'])
        assert int(r['added'])==increments.get(k,0)
        assert int(r['new_peer'])<=int(r['history'])
        assert int(r['retries'])<=sum(int(r[x]) for x in ('bound','prior','simultaneous'))
        assert r['births']==r['deaths']==r['switches']==r['sourced']=='0'
        assert int(r['old_rates'])==int(start==end)
        digest=tuple(r[x+'_sha256'] for _,x in files)
        assert groups.setdefault((v,s,peers.get(k,k)),digest)==digest
        if job:
            verify_shards(job,mode,r)
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==87*len(variants)*len(seeds)
    assert [sum(int(r[k]) for r in rows) for k in list(rows[0])[6:-4]]==expected
    assert sum(int(r['history']) for r in rows if r['old_rates']=='1')==saved


def exchange(rows,failed=()):
    want=cases.copy()
    failures=set()
    for r in rows:
        key=tuple(r[k] for k in keys)
        want.remove(key)
        assert all(r[k]=='1' for k in ('native','in_counts','in_xyz','in_rng'))
        results=tuple(r[k] for k in ('out_counts','out_xyz','out_rng'))
        assert all(x in ('0','1') for x in results)
        if '0' in results:
            failures.add(key)
    assert not want and failures==set(failed)
    assert any(int(r['bonds'])>0 for r in rows)


def prefixes(rows,jobs):
    want={(str(n),*k) for n,group in jobs.items() for k in group}
    for r in rows:
        want.remove(tuple(r[k] for k in ('job',*keys)))
        assert (r['initial'],r['edited'],r['comparisons'])==('2','26','16')
        assert len({r[f'edit{i}'] for i in range(4)})==4
        assert all(re.fullmatch('[0-9a-f]{64}',r[k]) for k in list(r)[7:])
    assert not want
