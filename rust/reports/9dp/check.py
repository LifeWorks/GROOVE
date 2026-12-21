"""Validate independent one-site state replay and original spatial contract."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
base = 'a9d88e39a9ebb0b5603358aec846051f6ba62ccd'
rev = '3a2d359bf14c6903e50c23c17f5e3eeee407c77e'
driver = '266f4095ea86384571cbcfa0e9319e18f7ab54af'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'states.tsv') == 'ea800c693b20d5e6a5de3c2f10d8c8137319d91a71fa83f930fa945b282d75c8'
    with (here/'states.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    models = {'plain', 'mixed', 'shared', 'always', 'zero'}
    cases = {'one': (1, 0, 24), 'four': (4, 0, 24), 'balanced': (4, 0, 24),
             'hybrid': (2, 0, 24), 'first': (4, 0, 7), 'down': (2, 7, 24),
             'up': (4, 8, 24), 'still': (1, 16, 16)}
    want = {(v, s, k) for v in models for s in ('1', '17', '832') for k in cases}
    seen, labels = {}, {}
    for r in rows:
        v, s, k = r['variant'], r['seed'], r['case']
        want.remove((v, s, k))
        n, a, b = cases[k]
        assert (n, a, b) == tuple(int(r[key]) for key in ('ranks', 'start', 'end'))
        assert float(r['max_error']) < 1e-12
        if v == 'always':
            assert int(r['edits']) == 9*(b-a)
        if v == 'zero' or k == 'still':
            assert int(r['edits']) == 0
        assert int(r['saves']) == len({t for t in range(a+1, b+1) if t % 8 == 0}|{b})
        key = 'sampled' if v in ('plain', 'mixed', 'shared') else v
        value = r['frames_sha256'], r['counts_sha256'], r['edits']
        assert seen.setdefault((key, s, a, b), value) == value
        assert labels.setdefault((v, s, a, b), r['labels_sha256']) == r['labels_sha256']
    assert not want
    assert [sum(int(r[k]) for r in rows) for k in ('edits', 'moves', 'empty', 'saves')] == [5610, 3007, 447, 285]
    assert sum(int(r['end'])-int(r['start'])+1 for r in rows) == 2160
    assert sum(int(r['ranks'])*int(r['saves']) for r in rows) == 780
    print('120 segments, 2160 frames, 5610 independent switches, 3007 owner changes, 780 shards')
    return rows


def verify(root, rows):
    for n, total in [(317293, 11), (317294, -1), (317295, 0), (317296, 519), (317298, 608), (317299, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+(base if n < 317298 else rev)+'\n')
        if total < 0:
            assert 'chunks_exact_to_as_chunks' in log and log.endswith('exit=101\n')
            continue
        assert log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
        if n == 317293:
            before = (root/'317019.bcm11/space.tsv').read_text().splitlines()
            assert len(before) == 94 and sorted(before) == sorted((folder/'space.tsv').read_text().splitlines())
        if n == 317295:
            assert 'exchange profiles match blocking calls' in log
    assert log.splitlines()[1] == 'Driver '+driver
    assert sha(folder/'states.tsv') == sha(here/'states.tsv')
    for r in rows:
        path = folder/r['variant']/r['seed']/r['case']
        for name, key in [('merged.tsv', 'frames'), ('observations.csv', 'labels'), ('counts.csv', 'counts')]:
            assert sha(path/name) == r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin'))) == int(r['saves'])*int(r['ranks'])
    print('Verified isolated contract, CI, functionality, shard replay and original merged data')


if __name__ == '__main__':
    results = check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]), results)
