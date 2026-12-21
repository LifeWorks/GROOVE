"""Verify multi-batch point placement, declared rows and restored observations."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='a255e9a386a2a29a5535e0659062f39a8d65ede0'
driver='510b9a02467d0960f452772d12e570cf8095241d'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'additions.tsv')=='3e015d6c66db7cf28448aaeb19064b9084c3bc99b5988a015c508829657a27ed'
    with (here/'additions.tsv').open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    labels='base parallel rate add change more last direct all staged restart first batch split pause later twice final'.split()
    variants='plain contact disabled dynamic'.split()
    want={(v,s,k) for v in variants for s in ('1','17','832','5') for k in labels}
    counts={'add':19,'more':12,'direct':31,'all':31,'first':19,'batch':19,'pause':12,'later':12}
    groups={}
    same={'parallel':'base','all':'direct','staged':'direct','split':'first','twice':'later'}
    for r in rows:
        v,s,k=r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        steps=int(r['last'])-int(r['first'])
        assert int(r['shards'])==max(1,steps)*int(r['ranks'])
        assert int(r['added'])==counts.get(k,0)
        assert int(r['new_peer'])<=int(r['history'])
        assert int(r['retries'])<=sum(int(r[x]) for x in ('bound','prior','simultaneous'))
        if v!='dynamic':
            assert r['births']==r['deaths']=='0'
        elif k in ('first','split'):
            assert r['births']==r['deaths']=='5'
        fields=[r[x+'_sha256'] for x in ('frames','counts','observations','changes')]
        assert groups.setdefault((v,s,same.get(k,k)),fields)==fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==1392
    keys='added retries prior bound simultaneous births deaths switches bonds breaks shards history new_peer sourced old_rates'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[
        2480,345,169,68,142,268,256,62,485,227,3184,81545,80986,80,112]
    print('288 segments, 2480 appended points, 345 retries, 3184 shards and 81545 encounters')
    return rows


def verify(root,rows):
    for job,total in ((317385,625),(317386,26),(317387,536),(317388,0),(317389,0),(317399,0)):
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    assert log.splitlines()[1]=='Driver '+driver
    assert len((root/'317386.bcm11/space.tsv').read_text().splitlines())==94
    assert sha(root/'317388.bcm11/birth.tsv')=='baaf1c6337775698a2c0748fcaa2adb5431f8a8c81db90b7a8cea55ab5e5bcfa'
    assert sha(root/'317389.bcm11/rates.tsv')=='82623d3f6df347036cabbf79605ccae2cd8ae58a361fd4ca98e1ab91239e0d18'
    assert sha(folder/'additions.tsv')==sha(here/'additions.tsv')
    for r in rows:
        path=folder/r['variant']/r['seed']/r['case']
        for file,key in [('merged.tsv','frames'),('counts.dat','counts'),
                         ('observables.dat','observations'),('changes.dat','changes')]:
            assert sha(path/file)==r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
    print('Original count, trajectory, observation and change files verified')


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    rows=check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows)
