"""Check spherical point batches on serial and distributed restarts."""
from pathlib import Path
import csv
import hashlib
import io
import itertools
import math
import re
import sys
import measure

here = Path(__file__).resolve().parent
code = 'd849d1b034cc2ccc4848e44c104b647daf1afba4'
driver = '5c6cabb4521d6b6b270acf0ae75b1ab9990d6901'
box = '3e015d6c66db7cf28448aaeb19064b9084c3bc99b5988a015c508829657a27ed'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def verify_domains(folder,rows,radius):
    for r in rows:
        path = folder/r['variant']/r['seed']/r['case']
        for file,key in [('merged.tsv','frames'),('counts.dat','counts'),
                         ('observables.dat','observations'),('changes.dat','changes')]:
            assert sha(path/file)==r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
        if radius:
            for p in read(path/'merged.tsv'):
                assert math.hypot(*(float(p[k]) for k in 'xyz'))<=radius+1e-12


def spatial(rows):
    labels='base parallel rate add change more last direct all staged restart first batch split pause later twice final'.split()
    want=set(itertools.product(('plain','contact','disabled','dynamic'),('1','17','832','5'),labels))
    counts={'add':19,'more':12,'direct':31,'all':31,'first':19,'batch':19,'pause':12,'later':12}
    groups={}
    peers={'parallel':'base','all':'direct','staged':'direct','split':'first','twice':'later'}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        steps=int(r['last'])-int(r['first'])
        assert int(r['shards'])==max(1,steps)*int(r['ranks'])
        assert int(r['added'])==counts.get(k,0)
        assert int(r['new_peer'])<=int(r['history'])
        assert int(r['retries'])<=sum(int(r[x]) for x in ('bound','prior','simultaneous'))
        if not int(r['retries']):
            assert int(r['wall_retry'])==0
        if v!='dynamic':
            assert r['births']==r['deaths']=='0'
        elif k in ('first','split'):
            assert r['births']==r['deaths']=='5'
        fields=[r[x+'_sha256'] for x in ('frames','counts','observations','changes')]
        assert groups.setdefault((v,s,peers.get(k,k)),fields)==fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==1392
    keys='added retries prior bound simultaneous births deaths switches bonds breaks shards history new_peer sourced old_rates wall_first wall_retry'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[
        2480,767,438,135,247,268,256,64,709,229,3184,88655,88165,82,112,2070,656]


def serial():
    expected=set()
    for suite,job,cases in measure.jobs:
        want=set(itertools.product(cases,map(str,measure.seeds),measure.orders))
        for r in read(here/(suite+'.tsv')):
            key=r['case'],r['seed'],r['order']
            want.remove(key)
            expected.add((str(job),*key))
            assert all(r[k]=='1' for k in ('native','in_counts','in_xyz','in_rng','out_counts','out_xyz','out_rng'))
            if suite=='dynamic_add':
                assert int(r['children'])==(10 if key[0]=='parent' else 9)
            else:
                assert 3<=int(r['bonds'])<=8
        assert not want
    for r in read(here/'prefixes.tsv'):
        expected.remove(tuple(r[k] for k in ('job','case','seed','order')))
        assert int(r['initial'])=={'parent':5,'bound_parent':4}.get(r['case'],2)
        assert int(r['edited'])==int(r['initial'])+24
        assert int(r['comparisons'])==(12 if r['job']=='317966' else 16)
        assert len({r[f'edit{i}'] for i in range(4)})==4
    assert not expected


def check(root):
    hashes = dict(line.split()[::-1] for line in (here/'tables.sha256').read_text().splitlines())
    assert hashes=={p.name:sha(p) for p in here.glob('*.tsv')}
    rows=read(here/'additions.tsv')
    spatial(rows)
    serial()
    if root:
        for n,count in ((317959,698),(317960,604)):
            log=(root/f'{n}.bcm11/job.log').read_text()
            assert log.startswith('Testing '+code+'\n') and log.endswith('exit=0\n')
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==count
        for n,radius in ((317963,6),(317964,0)):
            job=root/f'{n}.bcm11'
            log=(job/'job.log').read_text()
            assert log.startswith('Testing '+driver+'\nDriver '+driver+'\n') and log.endswith('exit=0\n')
            table=job/'additions.tsv'
            assert sha(table)==(sha(here/'additions.tsv') if radius else box)
            verify_domains(job,read(table),radius)
        for name,n,_ in measure.jobs:
            assert sha(root/f'{n}.bcm11'/(name+'.tsv'))==sha(here/(name+'.tsv'))
        text=io.StringIO()
        csv.writer(text,delimiter='\t',lineterminator='\n').writerows(measure.measure(root))
        assert text.getvalue()==(here/'prefixes.tsv').read_text()
    print('32 serial cases, 128 edit prefixes, 448 RNG comparisons and 288 spherical segments')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
