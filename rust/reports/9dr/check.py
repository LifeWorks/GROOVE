"""Verify mixed free and release-coupled owner transitions and observables."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = 'bd752e36c5acf1b5e065c8e49b1f62ca6dbbf078'
driver = '51944c262255b6052986565e17bcfba3ce26bdb7'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'coupled.tsv') == 'c147ec988b233b226b6dd41d8fd0c6b42d61f8618451229845c7aa5e5486248b'
    with (here/'coupled.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    labels = 'one four balanced hybrid first down up still'.split()
    variants = 'cycle chance inactive free blocked conflict mixed shared'.split()
    want = {(v, s, k) for v in variants for s in ('1', '17', '832') for k in labels}
    records = {}
    for r in rows:
        v, s, k = r['variant'], r['seed'], r['case']
        want.remove((v, s, k))
        steps = int(r['last']) - int(r['first'])
        if v == 'shared':
            assert list(records['mixed', s, k].values())[1:-1] == list(r.values())[1:-1]
            assert records['mixed', s, k]['observations_sha256'] != r['observations_sha256']
        if k in ('four', 'hybrid', 'balanced'):
            assert list(records[v,s,'one'].values())[4:] == list(r.values())[4:]
        if v == 'free':
            assert int(r['free']) == steps and r['bonds'] == '0'
        if v == 'inactive':
            assert r['coupled'] == '0'
        if v == 'cycle':
            assert r['coupled'] == r['breaks']
        if v == 'blocked':
            assert r['breaks'] == '0' and int(r['restored']) + int(r['bonds']) == steps
        if v == 'conflict' and k == 'one':
            assert int(r['reverted']) > 0
        records[v,s,k] = r
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows) == 3456
    keys = 'free coupled reverted restored bonds breaks history'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys] == [712, 387, 378, 651, 1151, 1104, 463]
    print('192 segments, 3456 frames, 1099 state changes, 378 reverted edits, 651 restored dimers')
    return rows


def verify(root, rows):
    for n, total in [(317306, 610), (317307, 13), (317308, 521), (317310, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
    assert len((root/'317307.bcm11/space.tsv').read_text().splitlines()) == 94
    assert log.splitlines()[1] == 'Driver '+driver
    assert sha(folder/'coupled.tsv') == sha(here/'coupled.tsv')
    for r in rows:
        path = folder/r['variant']/r['seed']/r['case']
        for name, key in [('merged.tsv','frames'), ('changes.dat','changes'), ('counts.dat','counts'),
                          ('observables.dat','observations')]:
            assert sha(path/name) == r[key+'_sha256']
    print('Original solver and driver, trajectories, event logs, counts and observations verified')


if __name__ == '__main__':
    results = check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]), results)
