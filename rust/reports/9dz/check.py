"""Check ordered-rate continuations, signed contact counters and preserved survival."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='705f627a1d1d35658026a2a68de5d4740c5d026d'
tables=[
    (317369,'rates.tsv','e13483e4430c1a0bb376076e13a90acd6409651e',
     'd628c849e822072be3749509cf4cd1c6ea7b4d119f55536da4f8b788c4be014d'),
    (317384,'extended.tsv','c9cbf87e46f960552150f8c26ab4fa6baf2cb837',
     '82623d3f6df347036cabbf79605ccae2cd8ae58a361fd4ca98e1ab91239e0d18'),
]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def check():
    for _,file,_,digest in tables:
        assert sha(here/file)==digest
    rows=read(here/'extended.tsv')
    assert [r for r in rows if r['seed']!='5']==read(here/'rates.tsv')
    variants='plain labeled forward reverse dynamic'.split()
    layouts='one four now changed split back revert still instant early later six twice stop constant direct resume extra'.split()
    expected={(v,s,k) for v in variants for s in ('1','17','832','5') for k in layouts}
    groups={}
    same={'four':'one','split':'changed','revert':'back','early':'instant',
          'twice':'later','direct':'constant'}
    for r in rows:
        case,seed,label=r['variant'],r['seed'],r['case']
        expected.remove((case,seed,label))
        assert int(r['shards'])==max(1,int(r['last'])-int(r['first']))*int(r['ranks'])
        assert float(r['error'])<7e-15
        assert int(r['previous'])<=int(r['history'])
        key=(case,seed,same.get(label,label))
        hashes=[r[k+'_sha256'] for k in ('frames','counts','observations','changes')]
        assert groups.setdefault(key,hashes)==hashes
    assert not expected
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==3060
    keys='bonds breaks switches births deaths shards history weighted sourced previous retired'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[57,81,18,74,95,6940,2054,1928,21,64,8]
    assert sum(int(r['switches']) for r in rows if r['variant']=='reverse')==2
    print('360 segments including the original 270, 2054 histories and 1928 weighted updates')


def verify(root):
    for job,total in [(317362,622),(317363,23),(317364,533),(317365,0),(317366,0)]:
        log=(root/f'{job}.bcm11/job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    for path,n in [('317363.bcm11/space.tsv',93),('317365.bcm11/domains.tsv',16),
                   ('317366.bcm11/collectives.tsv',105)]:
        assert len((root/path).read_text().splitlines())==n+1
    for job,file,driver,digest in tables:
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith(f'Testing {rev}\nDriver {driver}\n') and log.endswith('exit=0\n')
        assert sha(folder/'rates.tsv')==digest
        for r in read(here/file):
            path=folder/r['variant']/r['seed']/r['case']
            for name,key in [('merged.tsv','frames'),('counts.dat','counts'),
                             ('observables.dat','observations'),('changes.dat','changes')]:
                assert sha(path/name)==r[key+'_sha256']
            assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
    print('Both sample sets, decoded files, shard counts and earlier MPI regressions verified')


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
