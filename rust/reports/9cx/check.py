"""Verify archived contact controls, optionally against the original PBS jobs."""
import csv
import hashlib
import re
import sys
from collections import Counter
from pathlib import Path

here = Path(__file__).resolve().parent
solver = '40a29b645f46f34ff28bdeda9ca5f2e74eb05be2'
cases = 'convert reverse back zero-back equal-back swap separated rotate stationary'.split()
old = {
    317097: ('cf7da14c8eda80d88ddab3d74c0bd76261484077', 9, 57, 56, 0),
    317098: ('f56b6ad8c5adbb911f6f1bec29e52ea97e5b9444', 9, 107, 0, 1),
    317102: ('14f62fe1000e780eb65b0df2f0177cc506e951e5', 11, 129, 0, 1),
}
cases += ['unequal', 'swap-separated', 'weighted']


def table(name, columns):
    with (here / (str(name) + '.tsv')).open() as f:
        rows = list(csv.reader(f, delimiter='\t'))
    assert all(len(row) == columns for row in rows)
    return rows[1:]


def serial(name, kinds, passed, rejected):
    required = {(shape, case, str(seed)) for shape in ('box', 'sphere')
                for case in cases[:kinds]
                for seed in range(1, 17 if case in ('stationary', 'rotate') else 5)}
    rows = table(name, 14)
    assert sum(r[7:] == ['same']*7 for r in rows) == passed
    assert sum(r[7] == 'failed-full' for r in rows) == rejected
    for r in rows:
        required.remove(tuple(r[:3]))
        assert r[3] == 'same'
    assert not required
    return rows


def check():
    for name, (_, kinds, passed, rejected, _) in old.items():
        serial(name, kinds, passed, rejected)
    rows = serial('contact', 12, 144, 0)
    assert Counter(r[4] for r in rows) == {'same': 116, '126': 28}
    assert Counter(r[5] for r in rows) == {'same': 109, '130': 21, '131': 13, '130+131': 1}
    events = {}
    for shape, kind, seed, _, correction, adjustment, steps, *_ in rows:
        key = '-'.join((shape, kind, seed))
        times = [] if steps == '-' else list(map(int, steps.split(',')))
        assert times == sorted(set(times)) and all(1 <= t <= 10 for t in times)
        if kind in ('rotate', 'stationary', 'zero-back'):
            assert not times
        if '131' in adjustment:
            assert shape == 'sphere'
        if '130' in adjustment:
            assert kind in ('reverse', 'back', 'equal-back')
        events[key] = times
    assert sum(bool(v) for v in events.values()) == 48
    assert sum(map(len, events.values())) == 54
    assert sum(len(v) > 1 for v in events.values()) == 5
    segments = table('parallel', 7)
    required = {(key, part) for key in events for part in ('full', 'first', 'last')}
    signatures = {}
    for case, mode, part, ranks, threads, count, sha in segments:
        required.remove((case, part))
        assert mode == ('full' if part == 'full' else 'contacts')
        assert (ranks, threads) == (('2', '2') if part == 'last' else ('4', '1'))
        assert count == '14' and re.fullmatch('[0-9a-f]{64}', sha)
        assert signatures.setdefault((case, part == 'first'), sha) == sha
    assert not required
    return events, segments


def original(root, events, segments):
    def job(number, rev=solver, status=0):
        path = root / f'{number}.bcm11'
        lines = (path/'job.log').read_text().splitlines()
        assert lines[0] == 'Testing '+rev and lines[-1] == f'exit={status}', number
        return path
    for num, (rev, _, _, _, rc) in old.items():
        assert (job(num, rev, rc)/'results.tsv').read_bytes() == (here/f'{num}.tsv').read_bytes()
    serial_dir, mpi_dir = job(317103), job(317109)
    assert (serial_dir/'results.tsv').read_bytes() == (here/'contact.tsv').read_bytes()
    assert (mpi_dir/'parallel.tsv').read_bytes() == (here/'parallel.tsv').read_bytes()
    assert 'GUI job 317103.bcm11' in (mpi_dir/'job.log').read_text().splitlines()
    for name, expected in events.items():
        case = serial_dir/name
        with (case/'full/copy_numbers_time.dat').open() as f:
            rows = list(csv.reader(f))
        assert len(rows) == 12
        if 'B(s~P)' in rows[0]:
            values = [r[rows[0].index('B(s~P)')] for r in rows[1:]]
            assert [i for i in range(1, 11) if values[i] != values[i-1]] == expected
        else:
            assert not expected
        for file in ('restart.dat', 'trajectory.xyz', 'transition_matrix_time.dat', 'final_coords.xyz'):
            assert (case/'cpp/DATA'/file).read_bytes() == (case/'counted/DATA'/file).read_bytes()
    for case, mode, part, _, _, count, sha in segments:
        paths = (serial_dir/case/part, mpi_dir/('model-'+case)/(mode+'-'+part))
        for path in paths:
            assert hashlib.sha256((path/'restart.rsdat').read_bytes()).hexdigest() == sha
            assert sum(p.is_file() for p in path.rglob('*')) == int(count)
    for job_id, files in ((317104, 'models forms compare frames'), (317108, 'parallel')):
        for name in files.split():
            f = name+'.tsv'
            assert (job(job_id)/f).read_bytes() == (here.parent/'9cw'/f).read_bytes()
    functional = (job(317105)/'job.log').read_text()
    assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', functional, re.M))) == 484
    assert (job(317106)/'passed.txt').read_bytes() == (here.parent/'9cs/passed.txt').read_bytes()
    assert len((job(317107)/'switch_modes.tsv').read_text().splitlines()) == 19


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    events, segments = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), events, segments)
    print('144 serial splits, 54 state changes, 432 MPI segments, 6048 matching files')
