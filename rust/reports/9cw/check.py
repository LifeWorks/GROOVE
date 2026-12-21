"""Verify archived GUI controls, optionally against the original PBS outputs."""
import csv
import hashlib
import re
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
solver = 'cf7da14c8eda80d88ddab3d74c0bd76261484077'
old = '13921dc776d31ab8311ad64e7c1109415c39494c'
names = 'source sink switch bind macro coupled child contact release homo parent'.split()
names += ['labeled-' + x for x in 'bind source sink coupled child switch'.split()]
independent = {'source', 'sink', 'switch', 'parent', 'labeled-source', 'labeled-sink',
               'labeled-switch', 'labeled-child'}


def table(name):
    with (here / (name + '.tsv')).open() as f:
        rows = list(csv.reader(f, delimiter='\t'))
    assert all(len(row) == len(rows[0]) for row in rows)
    return rows[1:]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    baseline, forms = table('baseline'), table('forms')
    assert len(baseline) == 47 and len(forms) == 50
    assert sum(a != b for _, _, a, b, _ in baseline) == 28
    for group in (baseline, forms):
        assert len({(case, field) for case, field, *_ in group}) == len(group)
        assert all((a == b) == (flag == '1') for _, _, a, b, flag in group)
    assert all(flag == '1' for *_, flag in forms)
    assert {tuple(r[:2]) for r in baseline} < {tuple(r[:2]) for r in forms}

    for name in ('compare', 'frames', 'models'):
        assert [r[0] for r in table(name)] == names
    assert all(code == '0' for _, code, _ in table('models'))
    for name, *v in table('compare'):
        trajectory = 'legacy-7' if name in ('sink', 'labeled-sink') else 'repeat'
        assert v == ['0', 'same', 'repeat', trajectory, 'repeat', 'same'], name
    events = {case: {} for case in names}
    for case, species, *values in table('events'):
        assert len(values) == 11 and species not in events[case]
        events[case][species] = list(map(int, values))
    assert events['parent']['B(s)'] == [4, 5, 5, 6, 8, 8, 8, 11, 12, 14, 17]
    assert events['parent']['A(s)'] == [12]*11
    assert events['switch']['B(s~P)'][-1] == 6
    assert events['source']['A(s)'][-1] == 14 and events['sink']['A(s)'][-1] == 10
    for name, n, header, order, different, atoms in table('frames'):
        assert (n, different) == ('11', '-')
        if name in ('sink', 'labeled-sink'):
            assert (header, order) == ('(5, 2),(8, 2)', '8')
        else:
            assert (header, order) == ('-', '-')
        columns = events[name]
        total = sum((2 if '!' in key else 1)*v[-1] for key, v in columns.items())
        assert int(atoms) == 2*total
        if name.startswith('labeled-') and name != 'labeled-child':
            assert columns == events[name[8:]]
        if name in ('homo', 'contact', 'release'):
            bound, = (v for key, v in columns.items() if '!' in key)
            assert bound == ([0, 1]+[0]*9 if name == 'release' else [0]+[1]*10)

    required = {(x, 'full', 'full') for x in names}
    for name in names:
        modes = ('local', 'spatial', 'blocks') if name in independent else ('contacts',)
        required.update((name, mode, stage) for mode in modes for stage in ('first', 'last'))
    records = table('parallel')
    summaries = {}
    for case, mode, stage, ranks, threads, count, sha in records:
        required.remove((case, mode, stage))
        assert (ranks, threads) == (('2', '2') if stage == 'last' else ('4', '1'))
        assert int(count) >= 10 and re.fullmatch('[0-9a-f]{64}', sha)
        assert summaries.setdefault((case, stage == 'first'), sha) == sha
    assert not required and len(records) == 83
    return events, records


def original(root, events, records):
    def job(number, rev=solver):
        path = root / f'{number}.bcm11'
        lines = (path / 'job.log').read_text().splitlines()
        assert lines[0] == 'Testing ' + rev and lines[-1] == 'exit=0', number
        return path
    baseline = job(317084, old)
    assert (baseline/'forms.tsv').read_bytes() == (here/'baseline.tsv').read_bytes()
    serial = job(317087)
    parallel = job(317094)
    assert 'GUI job 317087.bcm11' in (parallel/'job.log').read_text().splitlines()
    for name in ('models', 'forms', 'compare', 'frames', 'parallel'):
        source = parallel if name == 'parallel' else serial
        file = name + '.tsv'
        assert (source/file).read_bytes() == (here/file).read_bytes()
    for name in names:
        directory = serial/('model-'+name)
        counts = 'copy_numbers_time.dat'
        with (directory/'full'/counts).open() as f:
            rows = list(csv.reader(f))
        assert len(rows) == 12
        assert {r[0]: list(map(int, r[1:])) for r in list(zip(*rows))[1:]} == events[name]
        lines = (directory/'full'/counts).read_bytes().splitlines(keepends=True)
        assert (directory/'DATA'/counts).read_bytes() == b''.join(lines + lines[-1:])
        for file in ('restart.rsdat', 'final_coords.xyz'):
            assert digest(directory/'full'/file) == digest(directory/'last'/file)
    for case, mode, stage, _, _, count, sha in records:
        location = 'model-'+case
        output = parallel/location/(mode+'-'+stage)
        assert len([p for p in output.rglob('*') if p.is_file()]) == int(count)
        assert digest(output/'restart.rsdat') == digest(serial/location/stage/'restart.rsdat') == sha
    functional = (job(317088)/'job.log').read_text()
    assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', functional, re.M))) == 481
    assert (job(317089)/'passed.txt').read_bytes() == (here.parent/'9cs/passed.txt').read_bytes()
    assert len((job(317090)/'switch_modes.tsv').read_text().splitlines()) == 19


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    events, records = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), events, records)
    print('50 form checks, 17 models, 187 frames, 83 MPI segments')
