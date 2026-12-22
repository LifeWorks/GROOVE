"""Rebuild all dimer motion results, including restarts on changed grids."""
import csv
import hashlib
import io
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'pbs'))
import domain_rules
import domain_rotation

solver = '11796d3f05f30279119c2e6853ab96050db7b703'
revision = '3ddcdf92a0d1071c76ab551919072c9d72687f08'
baseline = here.parent/'9dj/rules.tsv'


def check():
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 4
    for line in lines:
        sha, file = line.split()
        assert hashlib.sha256((here/file).read_bytes()).hexdigest() == sha
    for mode in ['both', 'one']:
        mobility = mode == 'both'
        motion = domain_rules.table(here/f'{mode}-motion.tsv')
        results = domain_rules.table(here/f'{mode}.tsv')
        assert len(motion) == len(results) == 132
        layouts = {layout[0]: layout[1:] for layout in domain_rules.layouts}
        expected = {(v, str(s), k) for v in domain_rules.variants
                    for s in domain_rules.seeds for k in layouts}
        frames = 0
        seen = {}
        for r, m in zip(results, motion):
            v, s, k = key = tuple(r[f] for f in ('model', 'seed', 'layout'))
            expected.remove(key)
            assert key == tuple(m[f] for f in ('model', 'seed', 'layout'))
            assert m['rotation'] == mode and 0 <= float(m['max_error']) < 1e-11
            grid, n, threads, _, start, end, _ = layouts[k]
            assert [r[f] for f in ('grid', 'ranks', 'threads', 'first', 'last')] == list(
                map(str, (grid, n, threads, start, end)))
            frames += end-start+1
            assert int(m['locked' if mobility else 'AR']) == 0
            if n == 1:
                assert int(m['transfers']) == int(m['cycles']) == int(r['cross']) == 0
            signature = tuple(r[f] for f in ('frames_sha256', 'events_sha256', 'histories_sha256'))
            label = (v == 'sparse', s, start, end)
            assert seen.setdefault(label, signature) == signature
        assert not expected and frames == 3396
        assert [sum(int(r[k]) for r in motion) for k in domain_rotation.metrics] == [
            3180, 3749 if mobility else 0, 0 if mobility else 3749, 51,
            775 if mobility else 785, 91 if mobility else 93, 0]
        assert sum(int(r['cycles']) for r in motion if r['layout'] == 'four') == 20
        assert sum(int(r['histories']) for r in results) == 113
    assert hashlib.sha256(baseline.read_bytes()).hexdigest() == (
        'cec2faa3bf771c4dcc6a07716d15d0608316da16df4ede42d8d29d4401a5b526')


def raw(root):
    def verify(n, rev):
        p = root/f'{n}.bcm11'
        log = (p/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.splitlines()[-1] == 'exit=0'
        return p, log
    for job, count in [(317854, 685), (317855, 594)]:
        _, log = verify(job, solver)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    for job, mode in [(317856, 'both'), (317857, 'one'), (317858, None)]:
        p, log = verify(job, revision)
        assert log.splitlines()[1] == 'Driver '+revision
        ref = here/f'{mode}.tsv' if mode else baseline
        assert (p/'rules.tsv').read_bytes() == ref.read_bytes()
        with ref.open() as f:
            reader = csv.reader(f, delimiter='\t')
            next(reader)
            assert list(reader) == [list(map(str, row)) for row in domain_rules.matrix(p)]
        if mode:
            assert 'Rotating '+mode in log.splitlines()
            out = io.StringIO()
            domain_rotation.verify(p, mode, out)
            assert out.getvalue() == (p/'rotation.tsv').read_text() == (here/f'{mode}-motion.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        raw(Path(sys.argv[1]))
    print('396 segments, 13,858 rigid steps, 184 crossing, migration and release cycles')
