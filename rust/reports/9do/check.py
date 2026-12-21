"""Validate stream merging on 96 full and decimated MPI trajectories."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = '1941a88753a5ab8b9dac36446c03e0412413906c'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'sparse.tsv') == '8d9f94f48855b29f8aa4bafe1b7a27b76a34bace7afec7cab1cb77d0315e1819'
    with (here/'sparse.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    assert len(rows) == 96
    assert [sum(int(r[k]) for r in rows) for k in ('steps', 'sampled', 'changes', 'unobserved_changes')] == [2328, 456, 2599, 2203]
    seen = {}
    for row in rows:
        label = row['case']
        a, b = {'first': (0, 7), 'last': (7, 32), 'still': (6, 6), 'resume': (6, 32)}.get(label, (0, 32))
        assert int(row['steps']) == b-a+1
        assert int(row['sampled']) == len({a, b}|{t for t in range(a, b+1) if t % 7 == 0})
        assert int(row['unobserved_changes']) <= int(row['changes'])
        if label == 'still' or row['variant'] == 'free':
            assert int(row['changes']) == 0
        key = row['variant'], row['seed'], a, b
        result = row['frames_sha256'], row['events_sha256']
        assert seen.setdefault(key, result) == result
    print('96 pairs, 2328 full and 456 sparse frames, 2599 changes including 2203 between samples')
    return rows


def verify(root, rows):
    for n, total in [(317289, 607), (317290, 518), (317291, 0), (317288, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
        if n == 317291:
            assert 'exchange profiles match blocking calls' in log
            assert len((folder/'collectives.tsv').read_text().splitlines()) == 106
    assert log.splitlines()[1:3] == ['Driver '+rev, 'EVENT_LOG=1 SNAPSHOTS=1 SPARSE=1']
    assert sha(folder/'sparse.tsv') == sha(here/'sparse.tsv')
    for name in ('events.tsv', 'output.tsv', 'snapshots.tsv', 'joined.tsv'):
        assert sha(folder/name) == sha(root/'317283.bcm11'/name)
    for r in rows:
        stem = Path(r['variant'])/r['seed']/r['case']
        dense, sparse = folder/stem, folder/'sparse'/stem
        assert sha(dense/'changes.dat') == sha(sparse/'changes.dat') == r['events_sha256']
        assert sha(sparse/'merged.tsv') == r['frames_sha256']
        for rank in range(int(r['ranks'])):
            for name in (f'events-{rank}.tsv', f'DATA/assoc_dissoc_time_{rank}.dat'):
                assert sha(dense/name) == sha(sparse/name)
    print('Full and sparse logs, original summary tables and exchange control match')


if __name__ == '__main__':
    results = check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]), results)
