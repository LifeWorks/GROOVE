"""Validate wall reflection, capture, restart and sparse output in a sphere."""
import csv
import hashlib
import io
from pathlib import Path
import re
import runpy
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'pbs'))
import domain_rotation as rotation
import domain_rules as rules

solver = '1bac506dfe41bb17f1cffee820580400d083d027'
first = '69f9cdf0775340fd225f1ab6fddae57c368e92a3'
complete = '91fcebe0a64e6c23b461e3c8d6ac8489f518dbae'
output = runpy.run_path(str(here.parent/'9fe/check.py'))
motion_counts = dict(both=[3445,3749,0,738,848,96,0,12108,98,0,1614],
                     one=[3445,0,3749,747,860,95,0,12108,98,0,1614])


def check(root):
    hashes = (here/'tables.sha256').read_text().splitlines()
    assert len(hashes) == 4
    for row in hashes:
        sha, name = row.split()
        assert hashlib.sha256((here/name).read_bytes()).hexdigest() == sha
    for mode, totals in motion_counts.items():
        motion = rules.table(here/f'{mode}-rotation.tsv')
        pairs = rules.table(here/f'{mode}-rules.tsv')
        assert len(motion) == len(pairs) == 176
        assert [sum(int(r[k]) for r in motion) for k in rotation.metrics+rotation.extra] == totals
        assert sum(int(r['last'])-int(r['first'])+1 for r in pairs) == 4528
        assert sum(int(r['histories']) for r in pairs) == 1443
        labels = {(case,str(seed),name):layout for case in rotation.sphere_variants
                  for seed in rules.seeds for name,*layout in rules.layouts}
        seen = {}
        for event, move in zip(pairs, motion):
            case, seed, name = label = tuple(event[k] for k in ('model','seed','layout'))
            assert tuple(move[k] for k in ('model','seed','layout')) == label
            grid,n,threads,_,start,end,_ = labels.pop(label)
            assert grid == event['grid']
            assert (n,threads,start,end) == tuple(int(event[k]) for k in ('ranks','threads','first','last'))
            assert move['rotation'] == mode and 0 <= float(move['max_error']) < 1e-13
            if case != 'slow':
                assert int(move['retry']) == 0
            if n == 1:
                assert int(event['cross']) == int(move['transfers']) == int(move['cycles']) == 0
            key = ('three' if case=='reversed' else case, seed,start,end)
            digest = tuple(event[k+'_sha256'] for k in ('frames','events','histories'))
            assert seen.setdefault(key, digest) == digest
        assert not labels
    output['verify'](here/'output', dict(sphere=317937), first,
                     dict(sphere=[80,1940,380,2152,1816,664,1100,676]), dict(sphere=26), root)


def originals(root):
    def verify(n, rev, status=0):
        p = root/f'{n}.bcm11'
        log = (p/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.splitlines()[-1] == 'exit='+str(status)
        return p, log
    for n, count in [(317929,696),(317930,602)]:
        _, log = verify(n, solver)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    for n, mode in [(317941,'both'),(317942,'one')]:
        old, earlier = verify(n-6, first, 1)
        assert "assert min(total[k] for k in extra if k != 'fixed') > 0" in earlier
        p, log = verify(n, complete)
        assert 'Rotating '+mode in log.splitlines() and 'Sphere 18' in log.splitlines()
        for name in ['rotation','rules']:
            path = p/f'{name}.tsv'
            assert (here/f'{mode}-{name}.tsv').read_bytes() == path.read_bytes()
            prefix = (old/path.name).read_bytes()
            assert len(prefix.splitlines()) == 133 and path.read_bytes().startswith(prefix)
        with (p/'rules.tsv').open() as src:
            reader = csv.reader(src, delimiter='\t')
            next(reader)
            assert list(reader) == [list(map(str,r)) for r in rules.matrix(p, rotation.sphere_variants)]
        motion = io.StringIO()
        rotation.verify(p, mode, motion, sphere=True)
        assert motion.getvalue() == (p/'rotation.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    root = Path(sys.argv[1]) if len(sys.argv)==2 else None
    check(root)
    if root:
        originals(root)
    print('352 segments, 9056 frames, 196 retries, 191 cross-owner cycles and 80 output pairs')
