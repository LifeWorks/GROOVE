"""Check every segment against the one-rank results and optional original PBS data."""
import csv
import hashlib
import io
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'pbs'))
import domain_planes as planes
import domain_rules as rules

solver = '4cc3e60f7fd09c8eb216af25262609db37921473'
driver = '1d5f977cd0acf3321d18b929a279647f96b59916'
totals = {
    'flat': [11788, 1034, 1057, 897, 5208, 316, 271, 54, 60, 2061, 0],
    'combined': [19354, 182, 571, 494, 2314, 141, 216, 42, 228, 843, 0],
}


def check():
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 4
    for line in lines:
        digest, path = line.split()
        assert hashlib.sha256((here/path).read_bytes()).hexdigest() == digest
    for mode, sums in totals.items():
        motion = rules.table(here/f'{mode}-motion.tsv')
        data = rules.table(here/f'{mode}.tsv')
        assert len(data) == len(motion) == 132
        assert [sum(int(r[k]) for r in motion) for k in planes.metrics] == sums
        assert sum(int(r['histories']) for r in data) == (532 if mode == 'flat' else 278)
        layouts = {k: rest for k, *rest in rules.layouts}
        expect = {(v, str(s), k) for v in planes.cases for s in rules.seeds for k in layouts}
        seen = {}
        for r, m in zip(data, motion):
            v, s, k = key = tuple(r[f] for f in ('model', 'seed', 'layout'))
            expect.remove(key)
            assert key == tuple(m[f] for f in ('model', 'seed', 'layout'))
            assert m['mode'] == mode and 0 <= float(m['max_error']) < 1e-11
            grid, n, threads, _, first, end, _ = layouts[k]
            assert (grid, n, threads, first, end) == (r['grid'], *(int(r[c]) for c in
                ['ranks', 'threads', 'first', 'last']))
            assert int(m['bind']) == sum(int(r[col]) for col in ('AA','AR','RR'))
            assert (int(m['cross']), int(m['release'])) == (int(r['cross']), int(r['releases']))
            assert int(m['cycle']) <= min(int(m['cross']), int(m['transfer']), int(m['release']))
            if n == 1:
                assert int(m['empty']) == int(m['cross']) == int(m['transfer']) == 0
            if mode == 'combined':
                assert int(r['AA']) == int(r['RR']) == 0
            sig = tuple(r[c] for c in ['frames_sha256', 'events_sha256', 'histories_sha256'])
            label = (v == 'slow', s, first, end)
            assert seen.setdefault(label, sig) == sig
        assert not expect
        assert sum(int(r['last'])-int(r['first'])+1 for r in data) == 3396


def raw(root):
    def verify(n, rev):
        job = root/f'{n}.bcm11'
        log = (job/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.splitlines()[-1] == 'exit=0'
        return job, log
    for n, count in [(317865, 686), (317866, 595)]:
        _, log = verify(n, solver)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    for n, mode in [(317867, 'flat'), (317868, 'combined')]:
        job, log = verify(n, driver)
        assert 'Driver '+driver in log.splitlines() and 'Planes '+mode in log.splitlines()
        ref = here/f'{mode}.tsv'
        assert (job/'rules.tsv').read_bytes() == ref.read_bytes()
        with ref.open() as f:
            reader = csv.reader(f, delimiter='\t')
            next(reader)
            rows = rules.matrix(job, planes.cases, planes.geometry(mode))
            assert list(reader) == [list(map(str, row)) for row in rows]
        out = io.StringIO()
        planes.verify(job, mode, out)
        assert out.getvalue() == (job/'motion.tsv').read_text() == (here/f'{mode}-motion.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        raw(Path(sys.argv[1]))
    print('264 segments, 6792 frames, 810 encounter histories, 96 full cross-domain cycles')
