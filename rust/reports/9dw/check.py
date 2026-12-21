"""Verify birth placement, remote encounter histories and the independent controls."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='a2cae9fef9e538383ff876f5eaebd6e2ced0e747'
driver='ad409f046401aceb8451d295d05548efbdc158aa'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def check():
    assert sha(here/'birth.tsv')=='baaf1c6337775698a2c0748fcaa2adb5431f8a8c81db90b7a8cea55ab5e5bcfa'
    assert sha(here/'population.tsv')=='d12467a397cb6834ca807b4ca9082510aca4e2f90b95b70cb4e95b971f07afa4'
    # Remove only communication counts, compare all other columns against 9du.
    prior=hashlib.sha256()
    for line in (here/'population.tsv').read_bytes().splitlines(keepends=True):
        parts=line.split(b'\t')
        prior.update(b'\t'.join(parts[:15]+parts[17:]))
    assert prior.hexdigest()=='b91bc5d4af3ceda2b2cb24d2d55ca7e63ac10da063905d90c354b50bd90de67e'
    controls=read(here/'population.tsv')
    assert [sum(int(r[k]) for r in controls) for k in ('routes','messages')]==[62166,53501]
    rows=read(here/'birth.tsv')
    labels='one four balanced hybrid first down up still thirds born later'.split()
    variants='free bound cycle mixed shared sparse'.split()
    want={(v,s,k) for v in variants for s in ('1','17','832') for k in labels}
    summary={}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        steps=int(r['last'])-int(r['first'])
        assert int(r['free'])+int(r['bound'])<=4*steps
        assert int(r['concurrent'])<=int(r['retry'])
        assert int(r['remote'])<=int(r['later'])<=int(r['history'])
        if int(r['ranks'])==1:
            assert r['remote']=='0'
        if v=='free':
            assert int(r['free'])==4*steps and r['bound']=='0'
        if v in ('bound','cycle'):
            assert r['free']=='0'
        if v!='sparse':
            assert r['unsampled']=='0'
        if k in ('one','four','balanced','hybrid','thirds'):
            fields=[r[x+'_sha256'] for x in ('frames','counts','observations','changes')]
            assert summary.setdefault((v,s),fields)==fields
        if v in variants[-3:]:
            fields=[r['counts_sha256'],r['changes_sha256']]
            assert summary.setdefault((s,k),fields)==fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==3510
    keys='free bound removed wall retry concurrent bonds breaks unsampled shards history later remote'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[
        4335,4497,5558,1954,2622,129,2750,2091,388,1332,12457,11968,5039]
    print('198 segments, 8832 births and 5039 remote histories involving children, 210 prior controls')
    return controls,rows


def verify(root,tables):
    for job,total in ((317342,620),(317343,21),(317344,531),(317345,0),(317347,0)):
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
        else:
            assert log.splitlines()[1]=='Driver '+(driver if job==317347 else rev)
    assert len((root/'317343.bcm11/space.tsv').read_text().splitlines())==94
    for rows,job,name,last in [(tables[0],317345,'population','centers'),(tables[1],317347,'birth','changes')]:
        folder=root/f'{job}.bcm11'
        assert sha(folder/f'{name}.tsv')==sha(here/f'{name}.tsv')
        for r in rows:
            path=folder/r['variant']/r['seed']/r['case']
            tail='centers.csv' if last=='centers' else 'changes.dat'
            for file,key in [('merged.tsv','frames'),('counts.dat','counts'),
                             ('observables.dat','observations'),(tail,last)]:
                assert sha(path/file)==r[key+'_sha256']
            assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
            calls=0
            for rank in range(int(r['ranks'])):
                traffic=read(path/f'traffic-{rank}.tsv')
                exchange=read(path/f'exchange-{rank}.tsv')
                assert len(traffic)==len(exchange)==int(r['last'])-int(r['first'])
                for a,b in zip(traffic,exchange):
                    assert a['step']==b['step']
                    assert int(b['allgather_calls'])==2*int(a['flags'])
                    assert int(b['alltoall_calls'])==2*int(a['rounds'])
                    calls+=int(a['rounds'])
            if name=='population':
                assert calls==int(r['routes'])
    print('Output hashes, v4 shard counts, exchange calls and original jobs verified')


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    results=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),results)
