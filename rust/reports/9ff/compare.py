"""Pre-registered axis, lag and displacement tests independent of 9fd."""
import csv
import gzip
import math
from pathlib import Path
import statistics
import sys

items = ['x', 'y', 'x2', 'y2', 'lag', 'xy', 'msd']
means = [0, 0, 1, 1, 0, 0, 1]
limits = [.04, .04, .06, .06, .04, .04, .08]


def values(data):
    a, b, c, d = data
    assert all(abs(n) <= 100 for n in data)
    x, y, u, v = [(value/math.sqrt(.778)) for value in [a-50, b, c-a, d-b]]
    return [(x+u)/math.sqrt(2), (y+v)/math.sqrt(2),
            (x*x+u*u)/2, (y*y+v*v)/2, (x*u+y*v)/2, (x*y+u*v)/2,
            ((x+u)**2+(y+v)**2)/4]


def compare(path):
    serial, distributed = [], []
    with (gzip.open(path, 'rt') if path.suffix == '.gz' else path.open()) as f:
        for i, fields in enumerate(csv.reader(f, delimiter='\t'), 100001):
            assert int(fields[0]) == i and len(fields) == 9
            serial.append(values(list(map(float, fields[1:5]))))
            distributed.append(values(list(map(float, fields[5:]))))
    assert len(serial) == len(distributed) == 65536
    out = ['metric\tmethod\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    ok = True
    for name, expected, limit, x, y in zip(items, means, limits, zip(*serial), zip(*distributed)):
        a, b = statistics.fmean(x), statistics.fmean(y)
        for test, sample in [('serial', [t-expected for t in x]),
                             ('distributed', [t-expected for t in y]),
                             ('paired', [r-l for l, r in zip(x,y)])]:
            delta = statistics.fmean(sample)
            half = 3.1*statistics.stdev(sample)/256
            passed = abs(delta)+half < limit
            ok &= passed
            nums = [a, b, delta, delta-half, delta+half, limit]
            out.append('\t'.join([name, test, *(f'{v:.9f}' for v in nums), str(int(passed))]))
    assert len(out) == 22
    return '\n'.join(out)+'\n', ok


if __name__ == '__main__':
    assert __debug__
    result, passed = compare(Path(sys.argv[1]))
    print(result, end='')
    if not passed:
        raise SystemExit('axis and lag criteria not met')
