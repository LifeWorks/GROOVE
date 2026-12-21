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
directions = ('reverse', 'back', 'zero-back', 'equal-back')
separated = ('separated', 'unequal', 'swap-separated', 'weighted')
variants = ('convert', *directions, 'swap', *separated, 'rotate', 'stationary')


def prepare(folder, shape, kind):
    association = kind in ('rotate', 'stationary')
    model = gui if association else fixed
    file = 'bind' if association else 'reverse' if kind in directions else 'convert'
    text = (model/(file+'.inp')).read_text()
    coord = (fixed/'contact.txt').read_text()
    if association:
        text = text.replace('A : 12', 'A : 1').replace('B : 4', 'B : 1')
        text = text.replace('onRate3Dka = 988.19', 'onRate3Dka = 0.01')
    if kind in ('back', 'zero-back', 'equal-back'):
        text = text.replace('B : 1 (s~U)', 'B : 1 (s~P)')
        if kind == 'zero-back':
            text = text.replace('offRatekb = 99.15', 'offRatekb = 0')
        elif kind == 'equal-back':
            text = text.replace('offRatekb = 99.15', 'offRatekb = 988.19')
    if kind in ('swap', 'swap-separated'):
        text = text.replace('    A : 1\n    B : 1 (s~U)', '    B : 1 (s~U)\n    A : 1')
        coord = coord.replace('COM    A', 'COM    C').replace('COM    B', 'COM    A').replace('COM    C', 'COM    B')
    if kind in separated:
        coord = coord.replace('-1.000', '-1.250').replace(' 1.000', ' 1.250')
    if shape == 'sphere':
        text = re.sub(r'start boundaries.*?end boundaries',
                      'start boundaries\n    isSphere = true\n    sphereR = 50\nend boundaries', text, flags=re.S)
    for name in ('A.mol', 'B.mol'):
        content = (model/name).read_text()
        if kind == 'unequal' and name == 'B.mol':
            content = content.replace('D = [10,10,10]', 'D = [5,5,5]')
        if kind == 'weighted':
            mass = 3 if name == 'B.mol' else 1
            content = content.replace('checkOverlap', f'mass = {mass}\ncheckOverlap')
        if kind == 'stationary':
            content = content.replace('Dr = [0.1,0.1,0.1]', 'Dr = [0,0,0]')
        (folder/name).write_text(content)
    (folder/'parms.inp').write_text(text)
    (folder/'initial.txt').write_text(coord)


def run(path, binary, args):
    with (path/(Path(binary).name+'.log')).open('a') as f:
        return subprocess.run([binary, *args], cwd=path, timeout=30, stdout=f, stderr=f).returncode


def counts(file):
    with file.open() as f:
        rows = list(csv.reader(f))
    assert len(rows) == 13 and rows[-1] == rows[-2]
    return {col[0]: tuple(map(int, col[1:-1])) for col in list(zip(*rows))[1:]}


def explicit_directions(file):
    # Expand a reversible state switch into two one-way contact rules to
    # measure the effect of the absent first reverse channel (#130).
    text = file.read_text()
    head, rule = text.split("start reactions\n")
    rule = rule.split("end reactions")[0]
    rate, = re.findall(r'offRatekb = (\S+)', rule)
    forward = re.sub(r'    offRatekb = \S+\n', '', rule.replace(' <-> ', ' -> '))
    backward = ''
    if float(rate) > 0:
        backward = forward.replace('s~U', 's~X').replace('s~P', 's~U').replace('s~X', 's~P')
        backward = backward.replace('onRate3Dka = 988.19', 'onRate3Dka = '+rate)
    file.write_text(head+'start reactions\n'+forward+backward+'end reactions\n')


def compare(path, shape, kind, seed):
    path.mkdir()
    prepare(path, shape, kind)
    args = ['-f', 'parms.inp', '-s', str(seed), '-c', 'initial.txt']
    prefix = 'sphere-' if shape == 'sphere' else ''
    versions = ['cpp', 'counted']
    if kind in directions:
        versions.append('explicit')
    if shape == 'sphere' and (kind in separated or kind in directions):
        versions.append('geometry')
    for version in versions:
        run_dir = path/version
        run_dir.mkdir()
        for f in ('A.mol', 'B.mol', 'parms.inp', 'initial.txt'):
            shutil.copy(path/f, run_dir/f)
        if version in ('explicit', 'geometry') and kind in directions:
            explicit_directions(run_dir/'parms.inp')
        rc = run(run_dir, base/(prefix+('counted' if version == 'explicit' else version)), args)
        if rc:
            return [shape, kind, seed, 'failed-'+version, rc]+['-']*9
    ref, corrected = (path/v/'DATA' for v in ('cpp', 'counted'))
    for f in ('restart.dat', 'trajectory.xyz', 'transition_matrix_time.dat', 'final_coords.xyz'):
        assert (ref/f).read_bytes() == (corrected/f).read_bytes(), (path, f)
    cn = 'copy_numbers_time.dat'
    original, labeled = counts(ref/cn), counts(corrected/cn)
    control = path/versions[-1]/'DATA'
    expected = counts(control/cn)
    effects = []
    previous = corrected
    for version in versions[2:]:
        other = path/version/'DATA'
        if any((other/f).read_bytes() != (previous/f).read_bytes() for f in (cn, 'trajectory.xyz')):
            effects.append('131' if version == 'geometry' else '130')
        previous = other
    effect = '+'.join(effects) or 'same'
    times = '-'
    if 'B(s~P)' in expected:
        p, u = expected['B(s~P)'], expected['B(s~U)']
        assert expected['A(s)'] == (1,)*11 and all(a+b == 1 for a,b in zip(p,u)), path
        state = (control/'restart.dat').read_bytes().split(b'#All Molecules and coordinates')[1].split(b'#All Complexes')[0]
        assert (b' P 0' if p[-1] else b' U 0') in state, path
        times = ','.join(str(i) for i in range(1,len(p)) if p[i] != p[i-1]) or '-'
    row = [shape, kind, seed, 'same', 'same' if original == labeled else '126', effect, times]
    for label, options in [('full', args), ('first', args+['--until','4']),
                           ('last', ['-f','parms.inp','-r','first/restart.rsdat'])]:
        rc = run(path, exe, options+['--out',label])
        if rc:
            return row+['failed-'+label]+['-']*6
    full = path/'full'
    assert all((full/f).read_bytes() == (path/'last'/f).read_bytes() for f in ('restart.rsdat','final_coords.xyz'))
    row.append('same')
    for f in (cn, 'trajectory.xyz', 'transition_matrix_time.dat', 'bound_pair_time.dat', 'mono_dimer_time.dat', 'final_coords.xyz'):
        actual, data = (full/f).read_bytes(), (control/f).read_bytes()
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
    writer.writerow('shape case seed control correction adjustment changes split counts xyz tables pairs hist final'.split())
    for shape in ('box', 'sphere'):
        for kind in variants:
            for seed in range(1, 17 if kind in ('rotate', 'stationary') else 5):
                r = compare(base/f'{shape}-{kind}-{seed}', shape, kind, seed)
                assert len(r) == 14
                writer.writerow(r)
                f.flush()
                results.append(r)
if mode == 'check':
    for row in results:
        assert row[3] == 'same' and row[7:] == ['same']*7, row
