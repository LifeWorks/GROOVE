"""Audit the 240 cases, the two isolated defects and the unaffected controls."""
import csv
import io
from itertools import product
from pathlib import Path
import re
import sys
from measure import collect, digest, keys, read, versions

here=Path(__file__).resolve().parent
files=['first.tsv','radius.tsv','fixed.tsv']
dimensions=[('point','arm','rod','center','tip'),('closed','inward','outward','both'),
            ('given','random'),('1','2','7','17','123','832')]
walls={('arm','17'):(7,1,1),('rod','2'):(5,0,2),('rod','832'):(4,0,2),
       ('center','2'):(5,1,2),('tip','17'):(7,1,2)}
controls={318122:(318098,'compartment_states'),318123:(318090,'exterior'),
          318127:(318093,'crossing'),318128:(318094,'competition'),318129:(318095,'concurrent')}


def check(root=None):
    manifest=(here/'tables.sha256').read_text().splitlines()
    assert len(manifest)==4
    for line in manifest:
        sha,name=line.split()
        assert digest(here/name)==sha
    assert {line.split()[1] for line in manifest}==set(files+['wall.tsv'])
    first,radius,fixed=[read(here/f) for f in files]
    assert len(first)==len(radius)==len(fixed)==240
    for key,r,s,t in zip(product(*dimensions),first,radius,fixed):
        shape,mode,start,seed=key
        for row in (r,s,t):
            assert tuple(row[k] for k in keys)==key
            assert row['cpp']=='0' and row['native']=='1'
            assert not int(row['enters']) or mode in ['inward','both']
            assert not int(row['exits']) or mode in ['outward','both']
        assert r==dict(s,**{'import':str(int(shape!='point'))})
        hit=walls.get((shape,seed)) if (mode,start)==('both','given') else None
        if hit:
            assert int(s['xyz'])==hit[0] and s['return']=='0'
        else:
            assert s==t
        assert t['counts']==t['xyz']==t['rng']=='-'
        assert t['import']==t['return']=='1'
    assert [sum(int(r[k]) for r in fixed) for k in ['enters','exits','simultaneous']]==[93,116,17]
    assert sum(int(r['enters'])+int(r['exits'])>0 for r in fixed)==102
    recorded=read(here/'wall.tsv')
    assert len(recorded)==5
    assert {(r['shape'],r['seed']):tuple(int(r[k]) for k in ('step','particle','site'))
            for r in recorded}==walls
    for r in recorded:
        assert r['mode']=='both' and r['start']=='given'
        assert 0<float(r['nearest'])<float(r['proposed'])<22
        assert 0.96<float(r['displacement'])<4 and 0<=float(r['residual'])<2e-6
    if root:
        for n,name in zip(versions,files):
            assert digest(root/f'{n}.bcm11/transit.tsv')==digest(here/name)
        result=io.StringIO()
        csv.writer(result,delimiter='\t',lineterminator='\n').writerows(collect(root))
        assert result.getvalue()==(here/'wall.tsv').read_text()
        for n in [318120,318121,*controls]:
            job=root/f'{n}.bcm11'
            log=(job/'job.log').read_text()
            assert log.startswith('Testing '+versions[318119]+'\n') and log.endswith('exit=0\n')
            if n in controls:
                old,table=controls[n]
                assert digest(job/(table+'.tsv'))==digest(root/f'{old}.bcm11'/(table+'.tsv'))
            else:
                assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))=={318120:711,318121:613}[n]
    print('187 -> 235 -> 240 matching cases, 209 transfers, 720 continuations and 5 wall reconstructions')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
