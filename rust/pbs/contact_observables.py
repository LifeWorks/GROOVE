"""Compare contact observables with state deltas and separate serial channels."""
import csv
from pathlib import Path
import re
import shutil
import subprocess
import sys

exe, source, mode = sys.argv[1:]
root = Path(source)
assert mode in ('probe', 'check')
obs = 'observables_time.dat'
cn = 'copy_numbers_time.dat'
ordinary = [cn, 'trajectory.xyz', 'bound_pair_time.dat', 'event_counters_time.dat',
            'transition_matrix_time.dat', 'mono_dimer_time.dat', 'final_coords.xyz']


def prepare(source, path, names):
    path.mkdir()
    for name in ('A.mol', 'B.mol', 'initial.txt'):
        shutil.copy(source/name, path/name)
    text = (source/'parms.inp').read_text()
    labels = iter(names)
    assert text.count('onRate3Dka') == len(names)
    text = re.sub(r'    onRate3Dka', lambda _: '    observeLabel = '+next(labels)+'\n    onRate3Dka', text)
    (path/'parms.inp').write_text(text)


def run(folder, exe, opts):
    with (folder/'run.log').open('a') as out:
        subprocess.run([exe, *opts], cwd=folder, stdout=out, stderr=out, timeout=30, check=True)


def table(folder, name):
    with (folder/name).open() as f:
        rows = list(csv.reader(f))
    if folder.name == 'DATA':
        assert rows[-1] == rows[-2]
        rows.pop()
    return rows


def same(actual, expected):
    return 'same' if actual == expected else 'diff'


def files(a, b):
    return same(all((a/f).read_bytes() == (b/f).read_bytes() for f in ordinary), True)


def test(base, shape, kind, seed):
    src = root/base
    directions = (src/'explicit').exists()
    geometry = (src/'geometry').exists()
    adjusted = 'geometry' if geometry else 'explicit' if directions else 'counted'
    alternate = directions and kind != 'zero-back'
    prefix = 'sphere-' if shape == 'sphere' else ''
    prepare(src, base, ['net'])
    args = ['-f', 'parms.inp', '-s', seed, '-c', 'initial.txt']
    for label, options in [('full', args), ('first', args+['--until', '4']),
                           ('last', ['-f', 'parms.inp', '-r', 'first/restart.rsdat'])]:
        run(base, exe, [*options, '--out', label])
    full = base/'full'
    prior = table(src/'full', cn)
    col = prior[0].index('B(s~P)')
    states = [int(row[col]) for row in prior[1:]]
    delta = [v-states[0] for v in states]
    times = [r[0] for r in prior[1:]]
    assert len(delta) == len(times) == 11
    net = [['Time (s)', 'net']]+[[t, str(n)] for t, n in zip(times, delta)]
    net_valid = (table(full, obs) == net and table(base/'first', obs) == net[:6]
                 and table(base/'last', obs) == [net[0], *net[5:]])
    split = same((full/'restart.rsdat').read_bytes(), (base/'last/restart.rsdat').read_bytes())
    assert (full/'restart.rsdat').read_text().startswith('NERDSS-RS 31 ')
    control = base/'adjusted'
    prepare(src/adjusted, control, ['up', 'down'] if alternate else ['up'])
    run(control, root/(prefix+('geometry' if geometry else 'counted')), args)
    run(control, exe, [*args, '--out', 'rs'])
    wanted = [['Time (s)', 'down', 'up']] if alternate else [['Time (s)', 'up'], ['0', '0']]
    up = down = 0
    changes = []
    for i, (a, b) in enumerate(zip(states, states[1:]), 1):
        up += int(b > a)
        down += int(b < a)
        if a != b:
            changes.append(str(i))
        assert up-down == delta[i]
        wanted.append([times[i], str(down), str(up)] if alternate else [times[i], str(up)])
    cpp = control/'DATA'
    nominal = base/'nominal'
    prepare(src/'cpp', nominal, ['net'])
    run(nominal, root/(prefix+'cpp'), args)
    direct = table(nominal/'DATA', obs)
    assert files(nominal/'DATA', src/'cpp/DATA') == 'same'
    migrations = ','.join(changes) or '-'
    return [shape, kind, seed, same(net_valid, True), same(direct, net), adjusted, migrations, split,
            files(full, src/'full'), files(cpp, src/adjusted/'DATA'), files(control/'rs', full),
            same(table(control/'rs', obs), wanted), same(table(cpp, obs), wanted),
            same(table(cpp, cn), prior), min(delta), max(delta), up, down]


with Path('results.tsv').open('w') as out, (root/'results.tsv').open() as src:
    writer = csv.writer(out, delimiter='\t', lineterminator='\n')
    writer.writerow('shape case seed net nominal reference changes split unlabeled adjusted explicit rust_labels cpp_labels states low high up down'.split())
    results = []
    for original in csv.DictReader(src, delimiter='\t'):
        shape, kind, seed = [original[key] for key in ('shape', 'case', 'seed')]
        if kind in ('rotate', 'stationary'):
            continue
        row = test(Path(f'{shape}-{kind}-{seed}'), shape, kind, seed)
        assert row[6] == original['changes']
        writer.writerow(row)
        out.flush()
        results.append(row)
assert len(results) == 80
if mode == 'check':
    for row in results:
        assert row[3] == 'same' and row[7:14] == ['same']*7, row
