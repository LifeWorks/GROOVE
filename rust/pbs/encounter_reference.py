"""Read encounter arrays directly from the original serial checkpoint."""
import csv
import math
from pathlib import Path
import sys


def weights(path, population=1000):
    rows = iter(path.read_bytes().splitlines())
    while not next(rows).startswith(b'#All Molecules'):
        pass
    if next(rows).split() != [str(population).encode()] * 2:
        raise ValueError('wrong population')
    out = {}
    for i in range(population):
        if int(next(rows).split()[0]) != i:
            raise ValueError('wrong slot')
        for _ in range(6):
            next(rows)
        for _ in range(2):
            bound = int(next(rows).split()[-1])
            next(rows)
            if bound:
                next(rows)
        peers, own, other, value, survival, distance = [next(rows).split() for _ in range(6)]
        for xs in (peers, own, other, value, survival, distance):
            if int(xs[0]) != len(peers)-1 or len(xs) != len(peers):
                raise ValueError('wrong array length')
        for k in range(1, len(peers)):
            key = tuple(sorted(((i, int(own[k])), (int(peers[k]), int(other[k])))))
            if key in out:
                raise ValueError('duplicate contact')
            out[key] = float(value[k])
    return out


def main(run, job):
    cache = {}
    passed = True
    with (run/'changes.tsv').open() as stream:
        print(next(stream).rstrip(), 'cpp', 'xyz_equal', sep='\t')
        for row in csv.reader(stream, delimiter='\t'):
            model, seed, step, a, s, b, t, old, new = row
            kind = model.split('/')[0]
            folder = run / f'{kind}-{seed}'
            path = folder / ('RESTARTS/restart97.dat' if step == '97' else 'DATA/restart.dat')
            if path not in cache:
                cache[path] = weights(path)
            cpp = cache[path].get(((int(a), int(s)), (int(b), int(t))), math.nan)
            rust = job / f'seed-{seed}' / ('8' if kind.startswith('closed') else '12')
            same = (folder/'DATA/final_coords.xyz').read_bytes() == (rust/'full/final_coords.xyz').read_bytes()
            print(*row, cpp, int(same), sep='\t')
            passed &= math.isclose(cpp, float(new), abs_tol=1e-12, rel_tol=0)
    with (run/'contacts.tsv').open('w') as output:
        print('model', 'seed', 'step', 'contacts', 'max_error', sep='\t', file=output)
        for index, kind in ((8, 'closed_homoTrimer'), (12, 'homoTrimer')):
            for seed in (1, 17, 123):
                folder = run / f'{kind}-{seed}'
                rust = job / f'seed-{seed}' / str(index)
                for step, segment, file in ((97, 'first', 'RESTARTS/restart97.dat'),
                                            (200, 'full', 'DATA/restart.dat')):
                    ref = weights(folder/file)
                    lines = (rust/segment/'restart.rsdat').read_bytes().splitlines()
                    start = 3 + 1000 + int(lines[1].split()[5]) + 2
                    errors = []
                    for line in lines[start:]:
                        a, s, b, t, _, _, w = line.split()
                        key = ((int(a), int(s)), (int(b), int(t)))
                        errors.append(abs(ref[key] - float(w)))
                    print(kind, seed, step, len(errors), max(errors), sep='\t', file=output)
                    passed &= all(error <= 1e-12 for error in errors)
    if not passed:
        raise ValueError('encounter weight mismatch')


if __name__ == '__main__':
    main(Path(sys.argv[1]), Path(sys.argv[2]))
