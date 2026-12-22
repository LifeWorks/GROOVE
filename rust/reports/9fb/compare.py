"""Seventeen prespecified confidence intervals for bulk pair rotation."""
import csv
import math
import statistics
import sys
from pathlib import Path

labels = 'first mean last continuous associations x y z translation'.split()
margins = [0.06]*4+[0.12]+[0.04]*3+[0.08]
size = 8192


def measure(fields):
    mask, count = map(int, fields[:2])
    x, y, z, msd = map(float, fields[2:])
    assert 0 <= mask < 1024 and math.isfinite(msd) and msd >= 0
    bits = [(mask >> t) & 1 for t in range(10)]
    assert count == sum(b > a for a, b in zip([0]+bits, bits))
    if bits[-1]:
        assert abs(math.sqrt(x*x+y*y+z*z)-1) < 5e-10
    else:
        assert (x, y, z, msd) == (0, 0, 0, 0)
    seen = int(mask == 1023)
    return [bits[0], sum(bits)/10, bits[-1], seen, count,
            seen*(x-math.exp(-.36)), seen*y, seen*z, seen*(msd-1)]


def compare(path):
    serial, distributed = [], []
    with path.open() as f:
        for i, row in enumerate(csv.reader(f, delimiter='\t'), 10001):
            assert len(row) == 13 and int(row[0]) == i
            serial.append(measure(row[1:7]))
            distributed.append(measure(row[7:]))
    assert len(serial) == len(distributed) == size
    lines = ['metric\tmethod\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    passed = min(sum(r[3] for r in method) for method in (serial, distributed)) >= 7000
    for k, bound, x, y in zip(labels, margins, zip(*serial), zip(*distributed)):
        comparisons = [('paired', [b-a for a, b in zip(x, y)])]
        if k in labels[5:]:
            comparisons += [('serial', x), ('distributed', y)]
        for method, obs in comparisons:
            mean = statistics.mean(obs)
            width = 3.05*statistics.stdev(obs)/math.sqrt(size)
            ok = abs(mean)+width < bound
            passed &= ok
            nums = (statistics.mean(x), statistics.mean(y), mean, mean-width, mean+width, bound)
            lines.append('\t'.join([k, method, *(f'{n:.9f}' for n in nums), str(int(ok))]))
    assert len(lines) == 18
    return '\n'.join(lines)+'\n', passed


if __name__ == '__main__':
    assert __debug__
    out, accepted = compare(Path(sys.argv[1]))
    print(out, end='')
    if not accepted:
        raise SystemExit('rotation equivalence not established')
