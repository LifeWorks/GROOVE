"""Validate stored summaries or replay 317906 directly from rank files."""
from pathlib import Path
import hashlib
import io
import re
import sys
from measure import matrix, table, models, tracks, layouts, seeds, metrics

here = Path(__file__).resolve().parent
solver = '62594513252394385f82a1077dc4af7da790c26c'
driver = 'b9e201caec20c34c97c882d9ed3312522e27bac7'
collector = 'ceeaea95205cd777afc5eb457663478d7be2a343'


def check():
    sha, file = (here/'tables.sha256').read_text().split()
    assert file == 'tracks.tsv' and hashlib.sha256((here/file).read_bytes()).hexdigest() == sha
    data = table(here/file)
    assert len(data) == 352
    totals = [sum(int(r[k]) for r in data) for k in metrics]
    assert totals == [18398, 1597, 1366, 226, 313, 1657, 1574, 455, 1548, 119, 57, 32, 9187, 2678]
    assert max(float(r['max_error']) for r in data) < 8e-15
    assert sum(int(r['last'])-int(r['first'])+1 for r in data) == 9056
    expected = {(m, str(s), name): layout for m in models for s in seeds for name, *layout in layouts}
    ref, axes = {}, {}
    for row in data:
        case, seed, label = key = tuple(row[k] for k in ['model','seed','layout'])
        grid, n, threads, _, start, end, _ = expected.pop(key)
        assert grid == row['grid']
        assert (n, threads, start, end) == tuple(int(row[k]) for k in ('ranks','threads','first','last'))
        assert int(row['cycle']) <= min(int(row[k]) for k in ('moved','cross','release'))
        assert int(row['cross']) <= int(row['bind']) <= int(row['proposals'])
        if case not in ('transfer', 'opposite'):
            assert int(row['switch']) == 0
        if n == 1:
            assert not any(int(row[k]) for k in ('cross','moved','empty'))
        f, e, h, x = tuple(row[k+'_sha256'] for k in ['frames','events','histories','axial'])
        assert ref.setdefault((case, seed, start, end), (f,e,h)) == (f,e,h)
        if case in tracks[:3]:
            assert axes.setdefault((seed, label), (x,e,h)) == (x,e,h)
    assert not expected


def raw(root):
    def verify(n, revision):
        path = root/f'{n}.bcm11'
        log = (path/'job.log').read_text()
        assert log.startswith('Testing '+revision+'\n') and log.splitlines()[-1] == 'exit=0'
        return path, log
    for n, count in [(317903, 692), (317904, 599)]:
        _, log = verify(n, solver)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    job, log = verify(317906, driver)
    assert 'Driver '+driver in log.splitlines()
    data, _ = verify(317910, collector)
    out = io.StringIO()
    matrix(job, out)
    assert out.getvalue() == (data/'9fg/tracks.tsv').read_text() == (here/'tracks.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        raw(Path(sys.argv[1]))
    print('352 segments, 9056 frames, 2678 encounter records, 57 cross-owner cycles, 32 track changes')
