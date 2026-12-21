"""Check #151–153 schedules, joins, archive keys and original snapshots."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = '86b8c359243b8de1377a310457a8c4c940868958'
first = '757b64ce0119b92ded7b0498d1234e11a9896a1e'
files = {
    'events.tsv': 'ca2e7431aa805ccdcc37efcbdc66d1fc1c16d88b5b3d8fb4f78fd636ab6a564e',
    'joined.tsv': '6040073e47f4f868243a91fc25fc434b2b879e0d09cc263f2eb1fd754dd81c5b',
    'output.tsv': '70da12477cca85ab63c0644807192626471c79913a573c2c08acb58a85145ea0',
    'snapshots.tsv': '42bb6a6f1c54c5da2122ac30c182b41cfaebcc7af5ec61d35a9fde3a4d4ad9f2',
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rows(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    for name, digest in files.items():
        assert sha(here/name) == digest
    old = b''.join(line for line in (here/'events.tsv').read_bytes().splitlines(True)
                   if line.split(b'\t')[2] not in (b'resume', b'still'))
    assert hashlib.sha256(old).hexdigest() == 'd3c307ce70ea6fdd31de47aa65926f5225b79b67f69a42f21915c40cf4c43a33'
    models = {'none', 'free', 'distinct', 'mixed', 'shared', 'canceled'}
    layouts = {'one': (1, 0, 32), 'four': (4, 0, 32), 'disabled': (4, 0, 32),
               'balanced': (4, 0, 32), 'first': (4, 0, 7), 'last': (2, 7, 32),
               'resume': (2, 6, 32), 'still': (4, 6, 6)}
    want = {(v, s, k) for v in models for s in ('17', '832') for k in layouts}
    data = rows('snapshots.tsv')
    seen = {}
    for row, frame, event in zip(data, rows('output.tsv'), rows('events.tsv')):
        key = v, seed, label = row['variant'], row['seed'], row['case']
        want.remove(key)
        assert all((x['variant'], x['seed'], x['case']) == key for x in (frame, event))
        n, start, stop = layouts[label]
        assert (int(frame['ranks']), int(frame['start']), int(frame['end'])) == (n, start, stop)
        period = 6 if v in ('mixed', 'shared', 'canceled') else 3
        assert period == int(row['period'])
        due = lambda k: {t for t in range(start+1, stop+1) if t % k == 0}
        assert int(row['archives']) == len(due(period)|due(8)|{stop})
        assert int(row['json']) == n*len(due(6)|{stop})
        assert int(row['groups']) == int(row['bonds'])
        if v == 'free':
            assert row['json'] == row['empty'] and row['groups'] == '0'
        if label == 'still':
            assert event['bonds'] == event['breaks'] == '0'
        match = v, seed, start, stop
        baseline = frame['frames_sha256'], row['groups'], event['sha256']
        assert seen.setdefault(match, baseline) == baseline
    assert not want
    assert [sum(int(r[k]) for r in data) for k in ('archives', 'json', 'empty', 'bonds')] == [762, 1320, 670, 849]
    assert sum(int(r['archives'])*int(r['ranks']) for r in data) == 2238
    assert sum(int(r['end'])-int(r['start'])+1 for r in rows('output.tsv')) == 2328
    print('96 segments, 2328 frames, 762 manifests, 2238 shards, 1320 JSON files, 849 occupied pairs')


def verify(root):
    for n, total in [(317281, 606), (317282, 517), (317284, 606), (317286, 517), (317283, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+(first if n in (317281, 317282) else rev)+'\n')
        assert log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
    assert log.splitlines()[1:3] == ['Driver '+rev, 'EVENT_LOG=1 SNAPSHOTS=1']
    for name, digest in files.items():
        assert sha(folder/name) == digest
    for r in rows('snapshots.tsv'):
        base = folder/r['variant']/r['seed']/r['case']
        paths = sorted([*base.glob('restart-*/*'), *base.glob('COMPLEXES/*')])
        assert len(paths) == int(r['archives'])*(1+int(r['ranks']))+int(r['json'])
        digest = ''.join(sha(p)+' '+str(p.relative_to(base))+'\n' for p in paths)
        assert hashlib.sha256(digest.encode()).hexdigest() == r['files_sha256']
    print('Verified both serial and functional passes and the original JSON and checkpoint files')


if __name__ == '__main__':
    check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]))
