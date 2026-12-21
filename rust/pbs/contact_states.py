"""Contrast contact-triggered changes against untouched and count-only serial controls."""
import csv
from pathlib import Path
import re
import shutil
import subprocess
import sys

exe, mode = sys.argv[1:]
assert mode in ('probe', 'check')
base = Path.cwd()
gui = base/'source/rust/tests/fixtures/gui'
fixed = gui/'state'
seeds = (1, 2, 3, 4)
variants = ('convert', 'reverse', 'back', 'zero-back', 'swap', 'separated', 'rotate', 'stationary')


def prepare(folder, shape, kind):
    association = kind in ('rotate', 'stationary')
    model = gui if association else fixed
    file = 'bind' if association else 'reverse' if kind in ('reverse', 'back', 'zero-back') else 'convert'
    text = (model/(file+'.inp')).read_text()
    coord = (fixed/'contact.txt').read_text()
    if association:
        text = text.replace('A : 12', 'A : 1').replace('B : 4', 'B : 1')
        text = text.replace('onRate3Dka = 988.19', 'onRate3Dka = 0.01')
    if kind in ('back', 'zero-back'):
        text = text.replace('B : 1 (s~U)', 'B : 1 (s~P)')
        if kind == 'zero-back':
            text = text.replace('offRatekb = 99.15', 'offRatekb = 0')
    if kind == 'swap':
        text = text.replace('    A : 1\n    B : 1 (s~U)', '    B : 1 (s~U)\n    A : 1')
        coord = coord.replace('COM    A', 'COM    C').replace('COM    B', 'COM    A').replace('COM    C', 'COM    B')
    if kind == 'separated':
        coord = coord.replace('-1.000', '-1.250').replace(' 1.000', ' 1.250')
    if shape == 'sphere':
        text = re.sub(r'start boundaries.*?end boundaries',
                      'start boundaries\n    isSphere = true\n    sphereR = 50\nend boundaries', text, flags=re.S)
    for name in ('A.mol', 'B.mol'):
        content = (model/name).read_text()
        if kind == 'stationary':
            content = content.replace('Dr = [0.1,0.1,0.1]', 'Dr = [0,0,0]')
        (folder/name).write_text(content)
    (folder/'parms.inp').write_text(text)
    (folder/'initial.txt').write_text(coord)


def run(path, binary, args):
    with (path/(Path(binary).name+'.log')).open('w') as f:
        return subprocess.run([binary, *args], cwd=path, timeout=30, stdout=f, stderr=f).returncode


def counts(file):
    with file.open() as f:
        rows = list(csv.reader(f))
    assert len(rows) == 13 and rows[-1] == rows[-2]
    return {col[0]: tuple(map(int, col[1:-1])) for col in list(zip(*rows))[1:]}


def compare(path, shape, kind, seed):
    path.mkdir()
    prepare(path, shape, kind)
    args = ['-f', 'parms.inp', '-s', str(seed), '-c', 'initial.txt']
    for version in ('cpp', 'counted'):
        run_dir = path/version
        run_dir.mkdir()
        for f in ('A.mol', 'B.mol', 'parms.inp', 'initial.txt'):
            shutil.copy(path/f, run_dir/f)
        rc = run(run_dir, base/version, args)
        if rc:
            return [shape, kind, seed, 'failed-'+version, rc]+['-']*8
    ref, corrected = (path/v/'DATA' for v in ('cpp', 'counted'))
    for f in ('restart.dat', 'trajectory.xyz', 'transition_matrix_time.dat', 'final_coords.xyz'):
        assert (ref/f).read_bytes() == (corrected/f).read_bytes(), (path, f)
    cn = 'copy_numbers_time.dat'
    original, expected = counts(ref/cn), counts(corrected/cn)
    times = '-'
    if 'B(s~P)' in expected:
        p, u = expected['B(s~P)'], expected['B(s~U)']
        assert expected['A(s)'] == (1,)*11 and all(a+b == 1 for a,b in zip(p,u)), path
        state = (ref/'restart.dat').read_bytes().split(b'#All Molecules and coordinates')[1].split(b'#All Complexes')[0]
        assert (b' P 0' if p[-1] else b' U 0') in state, path
        times = ','.join(str(i) for i in range(1,len(p)) if p[i] != p[i-1]) or '-'
    row = [shape, kind, seed, 'same', 'same' if original == expected else '126', times]
    for label, options in [('full', args), ('first', args+['--until','4']),
                           ('last', ['-f','parms.inp','-r','first/restart.rsdat'])]:
        rc = run(path, exe, options+['--out',label])
        if rc:
            return row+['failed-'+label]+['-']*6
    full = path/'full'
    assert all((full/f).read_bytes() == (path/'last'/f).read_bytes() for f in ('restart.rsdat','final_coords.xyz'))
    row.append('same')
    for f in (cn, 'trajectory.xyz', 'transition_matrix_time.dat', 'bound_pair_time.dat', 'mono_dimer_time.dat', 'final_coords.xyz'):
        actual, data = (full/f).read_bytes(), (corrected/f).read_bytes()
        if f == 'trajectory.xyz':
            repeat = b''.join(actual.splitlines(keepends=True)[-6:])
        elif f == 'transition_matrix_time.dat':
            repeat = actual[actual.rindex(b'time: '):]
        elif f == 'final_coords.xyz':
            repeat = b''
        else:
            repeat = actual.splitlines(keepends=True)[-1]
        row.append('same' if data == actual+repeat else 'diff')
    return row


results = []
with (base/'results.tsv').open('w') as f:
    writer = csv.writer(f, delimiter='\t', lineterminator='\n')
    writer.writerow('shape case seed control correction changes split counts xyz tables pairs hist final'.split())
    for shape in ('box', 'sphere'):
        for kind in variants:
            for seed in seeds:
                r = compare(base/f'{shape}-{kind}-{seed}', shape, kind, seed)
                assert len(r) == 13
                writer.writerow(r)
                f.flush()
                results.append(r)
if mode == 'check':
    for row in results:
        assert row[3] == 'same' and row[6:] == ['same']*7, row
