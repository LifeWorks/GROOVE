"""Verify signed contact changes and the additional early checkpoints."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = '841f6eda9237d28ffb16eff5c82433f93589d4fd'
signed = '5ced99cc7097f907ad0d8f86da4f92b9d8cc8fbf'
original = 'd639a8a25558c3852ac67162688265987da734e1'
driver = '15cbbe2d74d39dac3a90a2ff08c9eda7b7903a91'
prior = '65ddb18193c019a485447fd86d6764ab3b7ecb2ad36fc48556b9224d88cc604e'
extended = '7357cba2abbd093504e1632f55839bbf715959a317200d155c0b61280ef0a14b'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'contact.tsv') == extended
    with (here/'contact.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    labels = 'one four balanced hybrid first down up still touch continue'.split()
    variants = 'forward reverse mirror arrows bond blocked many separate shared'.split()
    want = {(v,s,k) for v in variants for s in ('1','17','832') for k in labels}
    full, dense = {}, {}
    for r in rows:
        v,s,k = r['variant'],r['seed'],r['case']
        want.remove((v,s,k))
        if k in labels[:4]:
            fields = [value for name,value in r.items() if name not in {
                'ranks','case','cross','shards','negative'}]
            assert full.setdefault((v,s),fields) == fields
        if v in variants[-3:]:
            fields = [r[field+'_sha256'] for field in ('frames','changes','counts')]
            assert dense.setdefault((s,k),fields) == fields
        if k in ('one','still'):
            assert r['cross'] == '0'
        if k not in ('touch','continue'):
            assert r['sourced'] == '0'
        if v == 'blocked':
            assert r['up'] == r['down'] == '0'
        if v != 'bond':
            assert r['bonds'] == r['breaks'] == '0'
        assert int(r['proposals']) == sum(int(r[x]) for x in ('lost','up','down','reverted','bonds'))
    assert not want
    keys = 'up down reverted proposals lost bonds breaks cross history sourced negative shards'.split()
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows) == 4590
    assert [sum(int(r[k]) for r in rows) for k in keys] == [168, 150, 48, 486, 108, 12, 12, 178, 2020, 7, 43, 1674]
    print('270 segments, 4590 frames, all layouts, choices and early checkpoints accounted for')
    return rows


def verify(root,rows):
    for n, total in [(317314,522),(317315,613),(317316,15),(317317,0),
                     (317318,524),(317320,0),(317321,0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+(signed if n==317314 else rev)+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
        if n in (317320,317321):
            assert log.splitlines()[1] == 'Driver '+(driver if n==317321 else original)
    assert len((root/'317316.bcm11/space.tsv').read_text().splitlines())==94
    assert sha(root/'317317.bcm11/coupled.tsv') == 'c147ec988b233b226b6dd41d8fd0c6b42d61f8618451229845c7aa5e5486248b'
    assert sha(root/'317320.bcm11/contact.tsv') == prior
    assert sha(folder/'contact.tsv') == extended
    with (root/'317320.bcm11/contact.tsv').open() as f:
        assert list(csv.DictReader(f,delimiter='\t')) == [r for r in rows if r['case'] not in ('touch','continue')]
    for r in rows:
        path = folder/r['variant']/r['seed']/r['case']
        for file,key in [('merged.tsv','frames'),('changes.dat','changes'),
                         ('counts.dat','counts'),('observables.dat','observations')]:
            assert sha(path/file) == r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin'))) == int(r['shards'])
    print('Signed reader, solver, repeated segments and v3 shard totals verified')


if __name__ == '__main__':
    results = check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),results)
