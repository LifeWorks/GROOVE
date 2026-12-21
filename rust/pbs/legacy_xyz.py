"""Verify each preserved coordinate row against the source and test downstream reads."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import sys

binary, gui, contact, exchange = map(Path, sys.argv[1:5])
mixed = list(map(Path, sys.argv[5:-1]))
assert len(mixed) in (0, 3) and __debug__
mode = sys.argv[-1]
assert mode in ('probe', 'check')
tool = binary/'nerdss-data'
base = Path.cwd()
records = []


def table(path):
    with path.open() as f:
        return list(csv.reader(f, delimiter='\t'))[1:]


def command(folder, name, args):
    with (folder/name).open('wb') as out, (folder/(name+'.log')).open('wb') as log:
        return subprocess.run(args, timeout=30, cwd=folder, stdout=out, stderr=log).returncode


def normalize(raw, points):
    # Frame boundaries come from the iteration lines, independently of
    # the row counts, timestamps and model used by the Rust program.
    lines = raw.splitlines(keepends=True)
    positions = [i-1 for i, row in enumerate(lines) if row.startswith(b'iteration: ')]
    assert positions[0] == 0
    frames = []
    repairs = []
    for start, end in zip(positions, positions[1:]+[len(lines)]):
        declared = int(lines[start])
        step = int(lines[start+1].split()[1])
        body = lines[start+2:end]
        assert all(len(line.split()) == 4 for line in body)
        assert declared >= len(body)
        if declared != len(body):
            repairs.append((step, declared, len(body)))
        frames.append((step, lines[start+1], body))
    repeat = int(len(frames) > 1 and frames[-1] == frames[-2])
    if points and not repeat and len(frames) > 1 and frames[-1][0] == frames[-2][0]:
        # This suite consists of centered one-site points. An original
        # terminal sample can follow the final slot compaction (#148).
        first, last = frames[-2], frames[-1]
        assert first[1] == last[1] and int(lines[positions[-2]]) > len(first[2])
        def centers(body):
            assert len(body) % 2 == 0 and body[::2] == body[1::2]
            return sorted(body[::2])
        assert centers(first[2]) == centers(last[2])
        repeat = 1
    if repeat:
        frames.pop()
    assert all(a[0] < b[0] for a, b in zip(frames, frames[1:]))
    expected = b''.join(str(len(rows)).encode()+b'\n'+title+b''.join(rows)
                        for _, title, rows in frames)
    return frames, expected, repairs, repeat


def check(group, case, variant, model, data, split=None):
    folder = base/'outputs'/f'{group}-{case}-{variant}'
    folder.mkdir()
    file = data/'trajectory.xyz'
    frames, expected, repairs, repeat = normalize(file.read_bytes(), group == 'mixed')
    n = sum(len(f[2]) for f in frames)
    last = frames[-1]
    options = [] if split is None else ['--restart-step', str(split)]
    rc = command(folder, 'clean.xyz', [tool, 'legacy-xyz', '--model', model, '--counts',
                                       data/'copy_numbers_time.dat', *options, file])
    values = ['-']*4
    if rc == 0:
        clean = (folder/'clean.xyz').read_bytes()
        strict = command(folder, 'rows.csv', [tool, 'xyz', 'clean.xyz'])
        pdb = command(folder, 'last.pdb', [tool, 'xyz-pdb', '--model', model, '--step', str(last[0]), 'clean.xyz'])
        values = ['same' if clean == expected else 'diff',
                  'ok' if not strict and len((folder/'rows.csv').read_bytes().splitlines()) == n+1 else 'diff',
                  'ok' if not pdb and sum(line.startswith(b'ATOM') for line in
                                         (folder/'last.pdb').read_bytes().splitlines()) == len(last[2]) else 'diff',
                  sha256(clean).hexdigest()]
    row = [group, case, variant, len(frames), n, len(repairs), repeat, rc, *values]
    records.append(row)
    writer.writerow(row)
    results.flush()


def standalone(case):
    folder = base/case
    folder.mkdir()
    src = base/'source/rust/tests/fixtures'/case
    if case == 'implicit':
        for name in ('IL.mol', 'B.mol'):
            shutil.copy(base/'source/sample_inputs/VALIDATE_SUITE/implicit_lipid'/name, folder)
        shutil.copy(src/'contact.inp', folder/'short.inp')
        args = ['-c', src/'contact.txt']
    else:
        for file in src.iterdir():
            shutil.copy(file, folder)
        args = []
    model = folder/'short.inp'
    assert not command(folder, 'run', [binary/'nerdss-rs', '-s', '123', '-f', model, *args, '--out', 'full'])
    check('templates', case, 'rust', model, folder/'full')


with (base/'xyz.tsv').open('w') as results:
    writer = csv.writer(results, delimiter='\t', lineterminator='\n')
    writer.writerow('group case variant frames rows lengths repeats exit normalized csv pdb sha256'.split())
    for name, *_ in table(gui/'compare.tsv'):
        path = gui/('model-'+name)
        for role, folder in [('cpp','DATA'), ('rust','full')]:
            check('gui', name, role, path/'parms.inp', path/folder)
    for shape, kind, seed, *_ in table(contact/'results.tsv'):
        name = '-'.join((shape, kind, seed))
        path = contact/name
        reference = next(path/v/'DATA' for v in ('geometry','explicit','counted') if (path/v/'DATA').is_dir())
        check('contact', name, 'control', path/'parms.inp', reference)
        check('contact', name, 'rust', path/'parms.inp', path/'full')
    for name, split, *_ in table(exchange/'independent.tsv'):
        path = exchange/('independent-'+name)
        if split == '1':
            check('independent', name, 'rust', path/'model.inp', path/'direct')
        check('independent', name, 'cpp-'+split, path/'model.inp', path/('cpp-'+split)/'DATA', split)
    for name in ('rigid', 'implicit'):
        standalone(name)
    if mixed:
        serial, original, adjusted = mixed
        for name, *_ in table(serial/'population.tsv'):
            model = serial/name/'parms.inp'
            for variant, source in [('original', original), ('adjusted', adjusted)]:
                assert model.read_bytes() == (source/name/'parms.inp').read_bytes()
                check('mixed', name, variant, model, source/name/'DATA')
            check('mixed', name, 'rust', model, serial/name/'full')
        for name, split, *statuses in table(serial/'exchange.tsv'):
            path = serial/name
            model = path/'parms.inp'
            for operation in ('peer', 'self'):
                variant = operation+'-'+split
                check('mixed', name, variant, model, path/variant/'DATA', split)
            imports = ['incoming', 'reload']
            if statuses[10] == '0':
                imports.append('original')
            for operation in imports:
                variant = operation+'-'+split
                check('mixed', name, variant, model, path/variant)
if mode == 'check':
    assert len(records) == (2622 if mixed else 358)
    for row in records:
        assert row[7:11] == [0, 'same', 'ok', 'ok'], row
