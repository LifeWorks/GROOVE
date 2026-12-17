"""Review the named v5 reweighting change without relaxing other comparisons."""
import csv
import math
from pathlib import Path
import sys


# Particle and site pairs from the independent seed sweep. The same pairs
# occur in both trimer models. Reject extra, missing and relocated changes.
DELTAS = {
    (97, 17): {(200, 0, 234, 1), (200, 1, 935, 0)},
    (200, 1): {(26, 1, 856, 0), (162, 0, 726, 1), (162, 1, 962, 0)},
    (200, 17): {(34, 0, 315, 1)},
    (200, 123): {(470, 1, 977, 0), (172, 1, 441, 0), (445, 1, 841, 0)},
}


def compare(step, seed, name, before, after):
    expected = DELTAS.get((step, seed), set())
    if name not in ('homoTrimer/parmTri6.inp', 'closed_homoTrimer/parmTri6.inp'):
        expected = set()
    if not expected:
        if before != after:
            raise ValueError('unexpected checkpoint difference')
        return
    a, b = before.splitlines(keepends=True), after.splitlines(keepends=True)
    fields = a[1].split()
    if (len(a) != len(b) or not all(v[0].startswith(b'NERDSS-RS 5 ') for v in (a, b))
            or int(fields[1]) != step or int(fields[2]) != 1000):
        raise ValueError('wrong snapshot')
    start = 3 + 1000 + int(fields[5]) + 2
    if a[1:start] != b[1:start] or len(a) != start + int(a[start-2].split()[-1]):
        raise ValueError('non-encounter change')
    changed = set()
    for left, right in zip(a[start:], b[start:]):
        if left == right:
            continue
        x, y = left.split(), right.split()
        if len(x) != 7 or x[:-1] != y[:-1] or len(y) != 7:
            raise ValueError('different contact, diffusion or distance')
        key = tuple(map(int, x[:4]))
        if key in changed or any(not math.isfinite(float(v)) or float(v) <= 0 for v in (x[6], y[6])):
            raise ValueError('invalid encounter')
        changed.add(key)
        print(name, seed, step, *key, x[6].decode(), y[6].decode(), sep='\t')
    if changed != expected:
        raise ValueError('unexpected set of changed contacts')


def main(old, new):
    print('input', 'seed', 'step', 'a', 'site_a', 'b', 'site_b', 'old', 'new', sep='\t')
    with (new / 'results.tsv').open() as stream:
        for i, row in enumerate(csv.DictReader(stream, delimiter='\t')):
            seed = int(row['seed'])
            path = Path(f'seed-{seed}') / str(i % 23 + 1)
            for step, segment in ((97, 'first'), (200, 'full')):
                file = path / segment / 'restart.rsdat'
                compare(step, seed, row['input'], (old/file).read_bytes(), (new/file).read_bytes())


if __name__ == '__main__':
    main(Path(sys.argv[1]), Path(sys.argv[2]))
