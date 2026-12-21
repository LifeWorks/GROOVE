"""Validate deciding-rank bond changes and canceled events in the P10 matrix."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
solver = '4822f4e12b60b07aec744127a59152362669c8ab'
driver = 'aff4e70ff457183735da6899d99595d14a35a081'
files = {
    'events.tsv': 'd3c307ce70ea6fdd31de47aa65926f5225b79b67f69a42f21915c40cf4c43a33',
    'output.tsv': '5a0fb088c24c6bb59892cc5032f0bab2fc097d26f97f6801b2e105bba4509c4a',
    'joined.tsv': '6040073e47f4f868243a91fc25fc434b2b879e0d09cc263f2eb1fd754dd81c5b',
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def rows(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    for name, digest in files.items():
        assert sha((here/name).read_bytes()) == digest
    for name, digest in [('output.tsv', '7d46d57a984f5a4ecbb66b39142c02a1a125b8dc4b457a8c391f683d21eaf7ee'),
                         ('joined.tsv', 'bfedfd69aef52e600009f17d203ab886d1a8b90593874c5856ce8757dec62502')]:
        assert sha(b''.join(r for r in (here/name).read_bytes().splitlines(True) if not r.startswith(b'canceled\t'))) == digest
    events = rows('events.tsv')
    names = {'none', 'free', 'distinct', 'mixed', 'shared', 'canceled'}
    layouts = {'one': 1, 'four': 4, 'disabled': 4, 'balanced': 4, 'first': 4, 'last': 2}
    want = {(v, s, k) for v in names for s in ('17', '832') for k in layouts}
    by_case = {}
    for e in events:
        key = v, s, k = e['variant'], e['seed'], e['case']
        want.remove(key)
        assert int(e['ranks']) == layouts[k] >= int(e['empty']) >= 0
        assert int(e['canceled']) == int(v == 'canceled' and s == '17' and k != 'last')
        if v == 'free':
            assert e['bonds'] == e['breaks'] == '0' and e['ranks'] == e['empty']
        by_case[key] = e
    assert not want
    for (v, s, k), e in by_case.items():
        baseline = by_case[v, s, 'one']
        if k in ('four', 'disabled', 'balanced'):
            assert e['sha256'] == baseline['sha256']
        if k == 'four':
            assert e['files_sha256'] == by_case[v, s, 'disabled']['files_sha256']
            for col in ('bonds', 'breaks', 'canceled'):
                assert int(e[col]) == sum(int(by_case[v, s, tag][col]) for tag in ('first', 'last'))
    assert [sum(int(e[k]) for e in events) for k in ('ranks', 'bonds', 'breaks', 'canceled', 'empty')] == [228, 1185, 1060, 5, 99]
    print('72 segments, 228 rank logs, 2245 changes and one canceled release in five paths')


def verify(root):
    for n, total in [(317277, 604), (317278, 515), (317279, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+solver+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
    assert log.splitlines()[1:3] == ['Driver '+driver, 'EVENT_LOG=1']
    for name, digest in files.items():
        assert sha((folder/name).read_bytes()) == digest
    for e in rows('events.tsv'):
        base = folder/e['variant']/e['seed']/e['case']
        logs = [base/f'DATA/assoc_dissoc_time_{r}.dat' for r in range(int(e['ranks']))]
        digest = ''.join(sha(path.read_bytes())+' '+path.name+'\n' for path in logs)
        assert sha(digest.encode()) == e['files_sha256']
        merged = (base/'changes.dat').read_bytes()
        assert sha(merged) == e['sha256']
        assert sorted(merged.splitlines()) == sorted(row for path in logs for row in path.read_bytes().splitlines())
        if e['case'] == 'one':
            assert merged == b''.join((base.parent/k/'changes.dat').read_bytes() for k in ('first', 'last'))
    print('Verified all original per-owner logs and changed-rank joins')


if __name__ == '__main__':
    check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]))
