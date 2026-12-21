"""Drive real text and GSL exchange in both directions from the tested GUI input."""
import csv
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
columns = 'case split path status xyz rng counts tables native'.split()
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
    rows.append([case, split, tag, status, *values])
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
            assert row[8] == 'same', row
    assert len(rows) == 17*13
