"""Verify the distributed output matrix and optional original PBS files."""
import csv
import hashlib
from pathlib import Path
import re
import sys


here = Path(__file__).resolve().parent
rev = '84bbb84a25e3b42817bba4b5a74179d1b00beea3'
driver = 'f9a80a23f6cb1c566ff76fe2868c077d2f722089'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rows(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    assert sha(here/'output.tsv') == '7d46d57a984f5a4ecbb66b39142c02a1a125b8dc4b457a8c391f683d21eaf7ee'
    assert sha(here/'joined.tsv') == 'bfedfd69aef52e600009f17d203ab886d1a8b90593874c5856ce8757dec62502'
    layouts = {'one': (1, 0, 32), 'four': (4, 0, 32), 'disabled': (4, 0, 32),
               'balanced': (4, 0, 32), 'first': (4, 0, 7), 'last': (2, 7, 32)}
    models = {'none', 'mixed', 'distinct', 'shared', 'free'}
    runs = {(v, s, tag) for v in models for s in ('17', '832') for tag in layouts}
    joins = {(v, s, table) for v in models for s in ('17', '832')
             for table in ('copy_numbers', 'histogram_complexes', 'observables')
             if table != 'observables' or v not in ('free', 'none')}
    reference = {}
    data = rows('output.tsv')
    for row in data:
        v, s, tag = [row[k] for k in ('variant', 'seed', 'case')]
        runs.remove((v, s, tag))
        n, start, stop = layouts[tag]
        assert (n, start, stop) == tuple(int(row[k]) for k in ('ranks', 'start', 'end'))
        enabled = tag != 'disabled'
        labels = int(v not in ('none', 'free'))
        assert int(row['tables']) == n*(2*enabled+labels)
        assert int(row['cifs']) == n*enabled*len({start, stop}|{t for t in range(start, stop+1) if t % 5 == 0})
        assert int(row['checksums']) == (0 if enabled else 28+labels*n)
        assert 0 <= int(row['empty_cifs']) <= int(row['cifs'])
        if tag == 'four':
            assert int(row['empty_cifs']) >= 2
        key = v == 'free', s, start, stop
        assert reference.setdefault(key, row['frames_sha256']) == row['frames_sha256']
    for row in rows('joined.tsv'):
        v, s, name = [row[k] for k in ('variant', 'seed', 'table')]
        joins.remove((v, s, name))
        assert int(row['observations']) == 13-int(name == 'observables' and v in ('mixed', 'distinct'))
    assert not runs and not joins
    assert sum(int(r['end'])-int(r['start'])+1 for r in data) == 1660
    assert [sum(int(r[k]) for r in data) for k in ('tables', 'cifs', 'empty_cifs', 'checksums')] == [414, 980, 207, 304]
    print('60 segments, 1660 frames, 414 tables, 980 CIFs, 26 joins, 304 file comparisons')


def verify(root):
    for n, total in [(317269, 603), (317270, 514), (317271, 0), (317273, 0)]:
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if total:
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
        if n == 317271:
            assert sha(folder/'domains.tsv') == sha(root/'317259.bcm11/domains.tsv')
    assert log.splitlines()[1] == 'Driver '+driver
    for name in ('output.tsv', 'joined.tsv'):
        assert sha(folder/name) == sha(here/name)
    for row in rows('output.tsv'):
        base = folder/row['variant']/row['seed']/row['case']
        assert sha(base/'merged.tsv') == row['frames_sha256']
        files = sorted([*(base/'DATA').glob('*'), *(base/'PDB').glob('*')])
        digest = ''.join(sha(f)+' '+str(f.relative_to(base))+'\n' for f in files)
        assert hashlib.sha256(digest.encode()).hexdigest() == row['files_sha256']
        if row['case'] == 'disabled':
            compare = [*base.glob('events-*'), *base.glob('particles-*'), *base.glob('restart-*/*'), *files]
            assert len(compare) == int(row['checksums'])
            for path in compare:
                assert sha(path) == sha(base.parent/'four'/path.relative_to(base))
    print('Verified source jobs, rank files, merged frames and unchanged checkpoints')


if __name__ == '__main__':
    check()
    if len(sys.argv) > 1:
        verify(Path(sys.argv[1]))
