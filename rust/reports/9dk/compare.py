"""Prespecified paired intervals for the four-point competition ensemble."""
import csv
import math
import statistics
import sys
from pathlib import Path

size = 8192
types = ['AA', 'AR', 'RR']
metrics = [s+'_'+k for s in ('first', 'mean', 'last') for k in types]
metrics += ['dimers_0', 'dimers_1', 'dimers_2', 'associations']


def outcomes(values):
    assert len(values) == 31 and all(v >= 0 for v in values)
    triples = [values[j:j+3] for j in range(0, 30, 3)]
    for aa, ar, rr in triples:
        assert 2*aa + ar <= 2 and 2*rr + ar <= 2
    minimum = sum(max(0, x-y) for x, y in zip(values[:30], [0]*3+values[:27]))
    assert minimum <= values[30] <= 20
    final = sum(triples[-1])
    means = [sum(col)/10 for col in zip(*triples)]
    return [*triples[0], *means, *triples[-1], *(int(i == final) for i in range(3)), values[30]]


def read(path):
    first, second = [], []
    with path.open() as f:
        for i, fields in enumerate(csv.reader(f, delimiter='\t'), 1):
            seed, *values = map(int, fields)
            assert seed == i and len(values) == 62
            first.append(outcomes(values[:31]))
            second.append(outcomes(values[31:]))
    assert len(first) == len(second) == size
    return first, second


def compare(path):
    first, second = read(path)
    output = ['metric\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    passed = True
    for metric, x, y in zip(metrics, zip(*first), zip(*second)):
        diffs = [b-a for a, b in zip(x, y)]
        mean = statistics.mean(diffs)
        width = 3*statistics.stdev(diffs)/math.sqrt(size)
        margin = .12 if metric == 'associations' else .06
        accept = abs(mean)+width < margin
        passed &= accept
        numbers = [statistics.mean(x), statistics.mean(y), mean, mean-width, mean+width, margin]
        output.append('\t'.join([metric, *(f'{v:.9f}' for v in numbers), str(int(accept))]))
    assert len(output) == 14
    return '\n'.join(output)+'\n', passed


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    output, passed = compare(Path(sys.argv[1]))
    print(output, end='')
    if not passed:
        raise SystemExit('equivalence not established')
