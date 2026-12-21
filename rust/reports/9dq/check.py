"""Compare the v2 single-template pair matrix with its v1 two-template control."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = '21b8e04f7924b710eeb941ec81ed70043a49fc3a'
driver = '1e30ffd307bfa2d649c2acdde3aa6a5cce257671'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'pairs.tsv') == 'd4dd19f2a521bc27f7051aae5ea8d9445754a57e2a21f60f99b30f30f8a7ba67'
    with (here/'pairs.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    cases = {'one', 'two', 'four', 'yz', 'hybrid', 'balanced', 'first', 'down', 'serial', 'up', 'same'}
    want = {(v, s, k) for v in ('three', 'reversed', 'sparse') for s in ('1', '17', '123', '832') for k in cases}
    summary = {}
    for r in rows:
        v, s, k = r['variant'], r['seed'], r['case']
        want.remove((v, s, k))
        assert 0 <= int(r['remote']) <= int(r['histories'])
        if r['ranks'] == '1':
            assert r['remote'] == '0'
        tag = v == 'sparse', s, r['first'], r['last']
        fields = [r[k] for k in ('changes','groups','histories','frames_sha256','changes_sha256')]
        assert summary.setdefault(tag, fields) == fields
    assert not want
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows) == 3396
    assert [sum(int(r[k]) for r in rows) for k in ('changes','groups','shards','histories','remote')] == [4090,2113,1140,113,77]
    print('132 segments, 3396 frames, 4090 changes, 2113 bonded groups and 113 encounters with 77 remote peers')
    return rows


def verify(root, rows):
    for n, total in [(317300, 609), (317303, 520), (317301, 0), (317302, 0), (317305, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
    assert log.splitlines()[1:3] == ['Driver '+driver, 'Reference 317302.bcm11']
    assert sha(root/'317301.bcm11/states.tsv') == 'ea800c693b20d5e6a5de3c2f10d8c8137319d91a71fa83f930fa945b282d75c8'
    old = root/'317302.bcm11'
    assert sha(old/'rules.tsv') == 'cec2faa3bf771c4dcc6a07716d15d0608316da16df4ede42d8d29d4401a5b526'
    assert sha(folder/'pairs.tsv') == sha(here/'pairs.tsv')
    for r in rows:
        stem = Path(r['variant'])/r['seed']/r['case']
        path = folder/stem
        for name, key in [('merged.tsv','frames'), ('changes.dat','changes'), ('counts.dat','counts')]:
            assert sha(path/name) == r[key+'_sha256']
        for rank in range(int(r['ranks'])):
            name = f'events-{rank}.tsv'
            assert sha(path/name) == sha(old/stem/name)
        assert len(list(path.glob('restart-*/rank-*.bin'))) == int(r['shards'])
    print('Original state and type tables, trajectories, counts, changes and event logs match')


if __name__ == '__main__':
    results = check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]), results)
