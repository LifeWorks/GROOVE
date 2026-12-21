"""Exercise vacancy reuse and the independent RX1 extension after every split."""
import csv
import hashlib
from pathlib import Path
import re
import shutil
import subprocess
import sys

exe, mode = sys.argv[1:]
base = Path.cwd()
cases = ('reuse', 'growth', 'zero', 'empty')
records = []


def run(folder, name, args):
    with (folder/(name+'.log')).open('w') as stream:
        try:
            return subprocess.run(args, cwd=folder, stdout=stream, stderr=stream, timeout=45).returncode
        except subprocess.TimeoutExpired:
            return 'timeout'


def compare(a, b):
    if not a.is_file() or not b.is_file():
        return 'missing'
    return 'same' if a.read_bytes() == b.read_bytes() else 'diff'


def ids(path):
    if path.is_file():
        for line in path.read_bytes().splitlines():
            if b' RX1 ' in line:
                return line.split(b' RX1 ')[1]
    return None


def compare_pair(a, b, step):
    left, right = [ids(d/f'RESTARTS/restart{step}.dat') for d in (a, b)]
    return ['missing' if not left or not right else 'same' if left == right else 'diff',
            compare(a/f'RESTARTS/rng_state{step}', b/f'RESTARTS/rng_state{step}')]


def prepare(name):
    path = base/('independent-'+name)
    path.mkdir()
    inputs = base/'source/rust/tests/fixtures/independent'
    text = (inputs/(('reuse' if name == 'empty' else name)+'.inp')).read_text()
    if name == 'empty':
        text = text.replace('A:24', 'A:1').replace('Phos:1', '').replace('0.024', '0.001')
        text = text.replace('100000   # s-1', '1000000000   # s-1')
    (path/'model.inp').write_text(text)
    for template in (base/'source/sample_inputs/VALIDATE_SUITE/create_destroy').glob('*.mol'):
        shutil.copy(template, path)
    return path, int(re.search(r'nItr\s*=\s*(\d+)', text).group(1))-1


def check(name):
    path, end = prepare(name)
    rust = [exe, '-f', 'model.inp', '--export-cpp']
    full = path/'direct'
    assert run(path, 'direct', [*rust, '-s', '123', '--out', 'direct']) == 0
    if name == 'empty':
        counts = [int(r.split(',')[1]) for r in (full/'copy_numbers_time.dat').read_text().splitlines()[1:]]
        assert counts[1] == 0 and max(counts[2:]) > 0
    for split in range(1, end):
        folder = path/f'cpp-{split}'
        folder.mkdir()
        source = full/'RESTARTS'
        data = source/f'restart{split}.dat'
        assert ids(data)
        shutil.copy(data, folder/'restart.dat')
        shutil.copy(source/f'rng_state{split}', folder/'rng_state')
        rc = run(folder, 'peer', [base/'peer', '-r', 'restart.dat', '-s', '123'])
        results = [name, split, end, rc]
        if rc:
            results.extend(['-']*6)
        else:
            out = folder/'RESTARTS'
            comparisons = [compare_pair(full, folder, t) for t in range(split+1, end+1)]
            for t, (identities, streams) in enumerate(comparisons, split+1):
                data = ids(full/f'RESTARTS/restart{t}.dat')
                assert data
                values = data.split()
                assert int(values[1]) == t
                trace.writerow([name, split, t, int(values[3]), int(values[2]), int(b' RO1 ' in data),
                                identities, streams, hashlib.sha256(data).hexdigest(),
                                hashlib.sha256((full/f'RESTARTS/rng_state{t}').read_bytes()).hexdigest()])
            results.extend(['same' if all(x == 'same' for x in col) else 'diff' for col in zip(*comparisons)])
            results.append(compare(full/'final_coords.xyz', folder/'DATA/final_coords.xyz'))
            last = path/f'back-{split}'
            status = run(path, last.name, [*rust, '--import-cpp', out/f'restart{end}.dat',
                                           '--cpp-rng', out/f'rng_state{end}', '--out', last.name])
            results.extend([status, compare(full/'rng_state', last/'rng_state'),
                            compare(full/'final_coords.xyz', last/'final_coords.xyz')])
        writer.writerow(results)
        output.flush()
        records.append(results)


with (base/'independent.tsv').open('w') as output, (base/'identities.tsv').open('w') as details:
    trace = csv.writer(details, delimiter='\t', lineterminator='\n')
    trace.writerow('case split step live next order ids rng metadata_sha256 rng_sha256'.split())
    writer = csv.writer(output, delimiter='\t', lineterminator='\n')
    writer.writerow('case split end cpp identities streams final back rng xyz'.split())
    for case in cases:
        check(case)
if mode == 'check':
    assert len(records) == 30
    for row in records:
        assert row[3:] == [0, 'same', 'same', 'same', 0, 'same', 'same'], row
