"""Predefined planar diffusion and binding comparisons for P11."""
from pathlib import Path
import csv
import math
import statistics
import sys

size = 8192
models = ['flat', 'combined']
outcomes = 'free_A free_R first mean last continuous associations motion'.split()
limits = [.08, .08, .06, .06, .06, .06, .12, .04]


def measure(row):
    a, b = map(float, row[:2])
    mask, n = map(int, row[2:4])
    d = float(row[4])
    assert 0 <= mask < 1024 and all(x >= 0 and math.isfinite(x) for x in (a, b, d))
    occupancy = [(mask >> t) & 1 for t in range(10)]
    assert sum(x < y for x, y in zip([0]+occupancy, occupancy)) == n
    assert occupancy[-1] or d == 0
    seen = int(mask == 1023)
    return [a, b, occupancy[0], sum(occupancy)/10, occupancy[-1], seen,
            n, seen*(d/(4*.49*.9)-1)]


def compare(folder):
    lines = ['model\tmetric\tmethod\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    ok = True
    for model in models:
        serial, distributed = [], []
        with (folder/f'{model}.tsv').open() as f:
            for i, row in enumerate(csv.reader(f, delimiter='\t'), 20001):
                assert int(row[0]) == i and len(row) == 11
                serial.append(measure(row[1:6]))
                distributed.append(measure(row[6:]))
        assert len(serial) == len(distributed) == size
        ok &= min(sum(row[5] for row in method) for method in [serial, distributed]) >= 500
        for name, limit, x, y in zip(outcomes, limits, zip(*serial), zip(*distributed)):
            tests = [('paired', [b-a for a, b in zip(x, y)])]
            if name in ['free_A', 'free_R', 'motion']:
                target = float(name != 'motion')
                tests.extend([('serial', [a-target for a in x]), ('distributed', [b-target for b in y])])
            for method, values in tests:
                delta = statistics.mean(values)
                half = 3.15*statistics.stdev(values)/math.sqrt(size)
                passed = abs(delta)+half < limit
                ok &= passed
                numbers = [statistics.mean(x), statistics.mean(y), delta, delta-half, delta+half, limit]
                lines.append('\t'.join([model, name, method, *(f'{v:.9f}' for v in numbers), str(int(passed))]))
    assert len(lines) == 29
    return '\n'.join(lines)+'\n', ok


if __name__ == '__main__':
    assert __debug__
    result, ok = compare(Path(sys.argv[1]))
    print(result, end='')
    if not ok:
        raise SystemExit('planar equivalence not established')
