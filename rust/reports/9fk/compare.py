"""Evaluate the prespecified 9fk wall displacement, occupancy and angle comparisons."""
import csv
import gzip
import math
from pathlib import Path
import statistics
import sys

size = 16384
outcomes = 'free_A free_R gap_A gap_R first mean last continuous associations motion gap axis_x axis_y axis_z'.split()
limits = [.08,.08,.06,.06,.06,.06,.06,.06,.12,.06,.06,.04,.04,.04]


def measure(row):
    a,b,mask,n,d,u,v,g,x,y,z = map(float, row)
    assert all(math.isfinite(float(s)) for s in row)
    assert min(a,b,d) >= 0 and min(u,v,g) >= -1e-10
    assert mask.is_integer() and 0 <= mask < 1024
    occ = [(int(mask) >> t) & 1 for t in range(10)]
    assert sum(i < j for i,j in zip([0]+occ, occ)) == n
    if occ[-1]:
        assert abs(math.hypot(x,y,z)*2-2) <= 1e-9
    else:
        assert d == g == x == y == z == 0.
    held = int(mask == 1023)
    return [a,b,u,v,occ[0],sum(occ)/10,occ[-1],held,n,
            held*d,held*g,held*(x-math.exp(-.36)),held*y,held*z]


def compare(path):
    lines = ['metric\tmethod\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    control, observed = [], []
    with gzip.open(path, 'rt') as f:
        for i,row in enumerate(csv.reader(f, delimiter='\t'),70001):
            assert len(row) == 23 and int(row[0]) == i
            control.append(measure(row[1:12]))
            observed.append(measure(row[12:]))
    assert len(control) == len(observed) == size
    ok = min(sum(r[7] for r in method) for method in (control,observed)) >= 2000
    for label, limit, x, y in zip(outcomes,limits,zip(*control),zip(*observed)):
        tests = [('paired', [b-a for a,b in zip(x,y)])]
        if label.startswith('axis_'):
            tests.extend([('serial', x), ('distributed', y)])
        for method, values in tests:
            delta = statistics.mean(values)
            half = 3.05*statistics.stdev(values)/math.sqrt(size)
            passed = abs(delta)+half < limit
            ok &= passed
            vals = [statistics.mean(x),statistics.mean(y),delta,delta-half,delta+half,limit]
            lines.append('\t'.join([label,method,*(f'{v:.9f}' for v in vals),str(int(passed))]))
    assert len(lines) == 21
    return '\n'.join(lines)+'\n', ok


if __name__ == '__main__':
    assert __debug__
    text, ok = compare(Path(sys.argv[1]))
    print(text, end='')
    if not ok:
        raise SystemExit('spherical wall equivalence not established')
