"""Verify free and release-coupled removals, restored pairs and sparse event logs."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='a8ec3a84bef3be446d81a979fb08927debe88ceb'
driver='13b26fe8e2827732ee1203087a2c9cf838cb1503'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'death.tsv')=='a6324ba2f9dae98cf8501264b00d19286c560123c44423b433ede4d3346b245f'
    with (here/'death.tsv').open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    labels='one four balanced hybrid first down up still thirds bound after'.split()
    variants='lower upper free blocked mixed shared sparse'.split()
    want={(v,s,k) for v in variants for s in ('1','17','832') for k in labels}
    summary={}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        steps=int(r['last'])-int(r['first'])
        assert int(r['cross'])<=int(r['bonds'])
        assert int(r['lower'])+int(r['upper'])<=int(r['breaks'])
        if v=='blocked':
            assert r['lower']==r['upper']==r['breaks']=='0'
            assert int(r['restored'])+int(r['bonds'])==steps
        if v!='sparse':
            assert r['unsampled']=='0'
        if k in ('one','four','balanced','hybrid','thirds'):
            fields=[r[x+'_sha256'] for x in ('frames','counts','observations','changes')]
            assert summary.setdefault((v,s),fields)==fields
        if v in variants[-3:]:
            fields=[r['counts_sha256'],r['changes_sha256']]
            assert summary.setdefault((s,k),fields)==fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==4095
    keys='free lower upper restored bonds breaks cross unsampled shards history negative'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[114,150,126,531,558,537,273,281,1596,0,439]
    print('231 segments, 4095 steps including boundaries, 390 removals and 531 restored releases')
    return rows


def verify(root,rows):
    for job,total in ((317335,618),(317336,19),(317337,529),(317339,0)):
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    assert log.splitlines()[1]=='Driver '+driver
    assert len((root/'317336.bcm11/space.tsv').read_text().splitlines())==94
    assert sha(folder/'death.tsv')==sha(here/'death.tsv')
    for r in rows:
        path=folder/r['variant']/r['seed']/r['case']
        for file,key in [('merged.tsv','frames'),('counts.dat','counts'),
                         ('observables.dat','observations'),('changes.dat','changes')]:
            assert sha(path/file)==r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
    print('Full and sparse event logs, v4 shard counts and original jobs verified')


if __name__=='__main__':
    results=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),results)
