"""Verify owner-local population accounting and partition-independent outputs."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = 'b2824c016937077b05e1b4885e713fba12289ac2'
driver = '9ff80ec1dfb21975502269aae58766ba58cc63db'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'population.tsv')=='122ab398a7c3262b3b925f7246c4adb40a2950524b3bd3b2210f1a76b6c49995'
    with (here/'population.tsv').open() as f:
        rows = list(csv.DictReader(f,delimiter='\t'))
    labels='one four balanced hybrid first down up still thirds split'.split()
    variants='extinct renew burst parents mix shared sparse'.split()
    want={(v,s,k) for v in variants for s in ('1','17','832') for k in labels}
    summary={}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        n=int(r['ranks'])
        steps=int(r['last'])-int(r['first'])
        rounds=2+(n-1).bit_length()+2*int(v not in variants[:3])
        assert int(r['routes'])==n*steps*rounds
        assert float(r['max_error'])<1e-11
        assert 0<=int(r['empty'])<=int(r['shards'])
        if v=='parents':
            assert int(r['parent'])==4*steps
        if v=='extinct':
            assert r['empty']==r['shards']
        if k in ('one','four','hybrid','balanced','thirds'):
            fields=[r[x+'_sha256'] for x in ('frames','counts','observations','centers')]
            assert summary.setdefault((v,s),fields)==fields
        if v in variants[-3:]:
            fields=[r['counts_sha256'],r['centers_sha256']]
            assert summary.setdefault((s,k),fields)==fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==3906
    keys='source parent remove switch retry points shards empty negative routes messages'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[
        24252,6264,29320,2796,2942,61683,1407,387,748,52350,42125]
    print('210 segments, 30516 births, 29320 removals, 2796 state changes and 1407 v4 shards')
    return rows


def verify(root,rows):
    for job,total in ((317328,616),(317329,17),(317330,527),(317331,0),(317332,0),(317333,0)):
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    assert log.splitlines()[1]=='Driver '+driver
    for path,n in [('317329.bcm11/space.tsv',93),('317331.bcm11/domains.tsv',16),
                   ('317332.bcm11/collectives.tsv',105)]:
        assert len((root/path).read_text().splitlines())==n+1
    assert sha(folder/'population.tsv')==sha(here/'population.tsv')
    for r in rows:
        path=folder/r['variant']/r['seed']/r['case']
        for file,key in [('merged.tsv','frames'),('counts.dat','counts'),
                         ('observables.dat','observations'),('centers.csv','centers')]:
            assert sha(path/file)==r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
        calls=0
        for rank in range(int(r['ranks'])):
            with (path/f'exchange-{rank}.tsv').open() as f:
                for row in csv.DictReader(f,delimiter='\t'):
                    assert row['allgather_calls']=='0'
                    calls+=int(row['alltoall_calls'])
        assert calls==2*int(r['routes'])
    print('Rank outputs verified and no all-gather in 52350 ordinary neighbor rounds')


if __name__=='__main__':
    results=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),results)
