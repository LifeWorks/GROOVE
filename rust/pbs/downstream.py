"""Check packaged reader output independently against continuation.pbs data."""
import csv
import hashlib
import math
from pathlib import Path
import subprocess
import sys


def frames(kind, data):
    lines = data.splitlines(keepends=True)
    if kind == 'counts':
        return lines[1:]
    result = []
    i = 0
    while i < len(lines):
        start = i
        if kind == 'xyz':
            i += 2 + int(lines[i])
            if i > len(lines):
                raise ValueError('short frame')
        else:
            if not lines[i].startswith(b'Time (s):'):
                raise ValueError('missing time')
            i += 1
            while i < len(lines) and not lines[i].startswith(b'Time (s):'):
                i += 1
        result.append(b''.join(lines[start:i]))
    return result


def check_join(reader, run, kind, name):
    first, last, full = [run / segment / name for segment in ('first', 'last', 'full')]
    merged = subprocess.check_output([reader, 'join', kind, first, last])
    left = frames(kind, first.read_bytes())
    right = frames(kind, last.read_bytes())
    raw = full.read_bytes()
    if kind == 'counts' and merged.splitlines()[0] != raw.splitlines()[0]:
        raise ValueError('wrong header')
    if left[-1] != right[0] or frames(kind, merged) != left + right[1:]:
        raise ValueError(f'{kind} boundary')
    # Step 97 is an extra observation outside the original output schedule.
    if left[:-1] + right[1:] != frames(kind, raw):
        raise ValueError(f'{kind} continuous run')
    return len(left) + len(right) - 1


def check_pdb(reader, model, path):
    pdb = subprocess.check_output([reader, 'xyz-pdb', '--model', model,
                                   '--step', '200', path]).splitlines()
    xyz = frames('xyz', path.read_bytes())[-1].splitlines()
    if (xyz[1] != b'iteration: 200' or pdb[0] != b'TITLE  PDB TIMESTEP 200'
            or pdb[-1] != b'END' or len(pdb) != int(xyz[0]) + 3):
        raise ValueError('unexpected PDB frame or count')
    cell = [float(pdb[1][i:i+9]) for i in (6, 15, 24)]
    for row, atom in zip(xyz[2:], pdb[2:-1]):
        label, *coords = row.split()
        if atom[:6] != b'ATOM  ' or atom[66:].strip() != label or len(coords) != 3:
            raise ValueError('PDB label')
        for i, value in enumerate(coords):
            actual = float(atom[30 + i*8:38 + i*8])
            expected = float(value) + cell[i] / 2
            if not math.isclose(actual, expected, abs_tol=0.050000001, rel_tol=0):
                raise ValueError('PDB coordinates')
    return int(xyz[0])


def main(job):
    reader, = (job / 'package').glob('*/bin/nerdss-data')
    inventory = job / 'source/rust/tests/fixtures/inventory/validation.tsv'
    models = [row.split('\t')[0] for row in inventory.read_text().splitlines()[1:]]
    with (job / 'results.tsv').open() as stream:
        hashes = {(r['input'], int(r['seed'])): r['sha256']
                  for r in csv.DictReader(stream, delimiter='\t') if r['exit'] == '0'}
    print('input', 'seed', 'counts', 'histograms', 'xyz', 'atoms', sep='\t')
    for seed in (1, 17, 123, 4096):
        for i, name in enumerate(models, 1):
            run = job / f'seed-{seed}' / str(i)
            print(run, name, file=sys.stderr)
            saved = (run / 'full/restart.rsdat').read_bytes()
            if hashlib.sha256(saved).hexdigest() != hashes[name, seed]:
                raise ValueError('wrong checkpoint')
            counts = check_join(reader, run, 'counts', 'copy_numbers_time.dat')
            hist = check_join(reader, run, 'histogram', 'histogram_complexes_time.dat')
            xyz = check_join(reader, run, 'xyz', 'trajectory.xyz')
            model = job / 'source/sample_inputs/VALIDATE_SUITE' / name
            atoms = check_pdb(reader, model, run / 'full/trajectory.xyz')
            print(name, seed, counts, hist, xyz, atoms, sep='\t')


if __name__ == '__main__':
    main(Path(sys.argv[1]))
