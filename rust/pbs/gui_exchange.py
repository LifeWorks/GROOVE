"""Drive real text and GSL exchange in both directions from the tested GUI input."""
import csv
import math
from pathlib import Path
import re
import shutil
import subprocess
import sys

exe, mode = sys.argv[1:]
assert mode in ('probe', 'check')
base = Path.cwd()
cpp = base/'cpp'
peer = base/'peer' if (base/'peer').exists() else cpp
columns = 'case split path status xyz rng counts tables native variation changed max_delta'.split()
rows = []


def invoke(path, name, args):
    with (path/(name+'.log')).open('w') as stream:
        try:
            return subprocess.run(args, cwd=path, stdout=stream, stderr=stream, timeout=30).returncode
        except subprocess.TimeoutExpired:
            return 'timeout'


def compare(a, b):
    if not (a.exists() and b.exists()):
        return 'missing'
    return 'same' if a.read_bytes() == b.read_bytes() else 'diff'


def clock_header(path):
    with path.open('rb') as f:
        header = [next(f).decode('ascii') for _ in range(10)]
    fields = dict(line.strip().split(' = ', 1) for line in header if ' = ' in line)
    return int(fields['currItr']), float(fields['currSimTime (s)']), float(fields['timestep'])


def return_clock(folder, split):
    # Reproduce the two C++ arithmetic segments exactly. A return at step
    # ten need not have the same floating representation as a fresh run.
    start, elapsed, dt = clock_header(folder/f'first-{split}/restart.dat')
    stop, seconds, current = clock_header(folder/f'outgoing-{split}/RESTARTS/restart10.dat')
    assert (start, stop) == (split, 10) and dt == current
    assert elapsed == start * dt * 1e-6
    assert seconds == (stop - start) * dt * 1e-6 + elapsed
    if seconds != stop * dt * 1e-6:
        return stop, seconds
    return None


def native_delta(original, resumed, clock=None):
    # Fields after the particle coordinates include site states, complex
    # clocks, transition records and the removal permutation.
    if not (original.exists() and resumed.exists()):
        return ['missing', '-', '-']
    a, b = [p.read_bytes().splitlines() for p in (original, resumed)]
    if clock is not None:
        assert b[0].split()[:2] == [b'NERDSS-RS', b'53']
        writer, layout, step, seconds = b[1].split()
        assert writer == a[1].split()[0] == b[2].split()[0]
        assert [b'NERDSS-RS', layout] == a[0].split()[:2]
        assert (int(step), float(seconds)) == clock
        assert int(b[2].split()[1]) == clock[0]
        print('Verified v53 origin', resumed.parent.parent.name, resumed.parent.name,
              layout.decode(), *clock)
        # Keep the actual byte comparison in the native column. Compare
        # the enclosed records below under the original field rules.
        b = [a[0], *b[2:]]
    if a == b:
        return ['time-origin' if clock is not None else 'exact', 0, '0']
    assert len(a) == len(b) and a[0].split()[:2] == b[0].split()[:2]
    left, right = a[1].split(), b[1].split()
    count = int(left[2])
    assert left[:4]+left[5:] == right[:4]+right[5:] and a[2] == b[2]
    assert a[3+count:] == b[3+count:], resumed
    renumbered = left[4] != right[4]
    deltas = []
    for i in range(3, count+3):
        x, y = a[i].split(), b[i].split()
        assert x[1] == y[1] and x[5:] == y[5:], resumed
        if x[0] != y[0]:
            renumbered = True
        for u, v in zip(x[2:5], y[2:5]):
            if u != v:
                delta = abs(float(u)-float(v))
                assert math.isfinite(delta)
                deltas.append(delta)
    category = 'legacy-ids' if renumbered else 'coordinates'
    assert deltas or renumbered
    return [category, len(deltas), format(max(deltas, default=0.), '.17g')]


def last(path, name):
    file = path/name
    if not file.is_file():
        return None
    data = file.read_bytes()
    if name == 'transition_matrix_time.dat':
        return data.split(b'time: ')[-1] if b'time: ' in data else None
    return data.splitlines()[-1] if data else None


def record(case, split, tag, status, reference, result, rng, native=True):
    values = ['-']*5
    if not status:
        values[:2] = [compare(reference/'final_coords.xyz', result/'final_coords.xyz'),
                      compare(reference/'rng_state', rng)]
        for i, name in enumerate(['copy_numbers_time.dat', 'transition_matrix_time.dat'], 2):
            a, b = last(reference, name), last(result, name)
            values[i] = 'missing' if a is None or b is None else 'same' if a == b else 'diff'
        if native:
            values[4] = compare(reference/'restart.rsdat', result/'restart.rsdat')
    clock = return_clock(result.parent, split) if tag == 'back' and not status else None
    details = native_delta(reference/'restart.rsdat', result/'restart.rsdat', clock) if native and not status else ['-']*3
    rows.append([case, split, tag, status, *values, *details])
    writer.writerow(rows[-1])
    output.flush()


def run(folder):
    case = folder.name
    path = base/('model-'+case)
    path.mkdir()
    for file in folder.iterdir():
        shutil.copy(file, path)
    model = path/'parms.inp'
    text = model.read_text()
    for option in ('checkPoint', 'restartWrite'):
        text, n = re.subn(r'(?mi)^([ \t]*'+option+r'\s*=\s*)\d+', r'\g<1>1', text)
        assert n == 1, (case, option)
    assert 'rngwrite' not in text.lower()
    model.write_text(text.replace('start parameters', 'start parameters\n    RNGwrite = 1'))
    seed = '1' if (path/'initial.txt').exists() else '207'
    fresh = ['-s', seed] + (['-c', 'initial.txt'] if seed == '1' else [])

    def rust(tag, end, pair=None):
        flags = fresh if pair is None else ['--import-cpp', pair[0], '--cpp-rng', pair[1]]
        return invoke(path, tag, [exe, '-f', model, '--export-cpp', '--until', str(end),
                                  '--out', tag, *flags])

    def check(tag, split, pair):
        result = path/(tag+'-'+str(split))
        status = rust(result.name, 10, pair)
        record(case, split, tag, status, direct, result, result/'rng_state')

    direct = path/'direct'
    rc = rust('direct', 10)
    if rc:
        record(case, 0, 'direct', rc, direct, direct, direct/'rng_state')
        return
    rc = invoke(path, 'fresh', [cpp, '-f', 'parms.inp', *fresh])
    record(case, 0, 'fresh', rc, direct, path/'DATA', path/'RESTARTS/rng_state10', False)
    for split in (1, 4, 8):
        if rc == 0:
            check('incoming', split, (path/f'RESTARTS/restart{split}.dat', path/f'RESTARTS/rng_state{split}'))
        first = path/('first-'+str(split))
        code = rust(first.name, split)
        if code:
            record(case, split, 'first', code, direct, first, first/'rng_state')
            continue
        check('reload', split, (first/'restart.dat', first/'rng_state'))
        resumed = path/('outgoing-'+str(split))
        resumed.mkdir()
        for file in ('restart.dat', 'rng_state'):
            shutil.copy(first/file, resumed)
        status = invoke(resumed, 'cpp', [peer, '-r', 'restart.dat', '-s', seed])
        rng = resumed/'RESTARTS/rng_state10'
        record(case, split, 'outgoing', status, direct, resumed/'DATA', rng, False)
        if not status:
            check('back', split, (resumed/'RESTARTS/restart10.dat', rng))


folders = sorted(p for p in (base/'inputs').iterdir() if p.is_dir())
assert len(folders) == 17
with (base/'exchange.tsv').open('w') as output:
    writer = csv.writer(output, delimiter='\t', lineterminator='\n')
    writer.writerow(columns)
    for folder in folders:
        run(folder)
if mode == 'check':
    for row in rows:
        assert row[3] == 0 and row[4:8] == ['same']*4, row
        if row[2] == 'reload':
            assert row[8:10] == ['same', 'exact'], row
        if row[2] in ('incoming', 'back'):
            legacy = row[0] in ('sink', 'labeled-sink') and (
                (row[2] == 'incoming' and row[1] == 8) or (row[2] == 'back' and peer == cpp))
            assert (row[9] == 'legacy-ids') == legacy and float(row[11]) < 1e-12, row
    assert len(rows) == 17*13
