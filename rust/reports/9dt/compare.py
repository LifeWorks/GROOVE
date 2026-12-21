"""Evaluate the 20 prespecified comparisons using paired seed differences."""
import csv
import math
from pathlib import Path
import statistics
import struct
import sys

size = 8192
cases = ('L','H','Bond')


def distance(word):
    number, = struct.unpack('<d',struct.pack('<Q',word))
    assert 0 <= number < math.inf
    return number


def outcomes(case, raw):
    state, bonded, a, b = raw
    assert 0 <= state < 1024 and 0 <= bonded < 1024
    first = int(case=='H')
    labels = [(state>>k)&1 for k in range(10)]
    dimers = [(bonded>>k)&1 for k in range(10)]
    changes = sum(x!=y for x,y in zip([first]+labels,labels))
    result = {
        'first': int(labels[0]!=first),
        'mean': sum(x!=first for x in labels)/10,
        'last': int(labels[-1]!=first),
        'changes': changes,
        'msd': (distance(a)+distance(b))/60,
    }
    if case == 'Bond':
        assert changes <= 1
        assert all(h>=d for h,d in zip([first]+labels,dimers))
        result['dimer_mean'] = sum(dimers)/10
        result['dimer_last'] = dimers[-1]
        result['associations'] = sum(x<y for x,y in zip([0]+dimers,dimers))
    else:
        assert bonded == 0
        result['returned'] = int(changes>=2)
    return result


def compare(file):
    reports = ['case\tmetric\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    passed = True
    with Path(file).open() as f:
        rows = csv.reader(f,delimiter='\t')
        for name in cases:
            samples = []
            for seed in range(10001,10001+size):
                case, i, *fields = next(rows)
                assert case == name and int(i) == seed and len(fields)==8
                sample = [int(x) for x in fields]
                samples.append((outcomes(name,sample[:4]),outcomes(name,sample[4:])))
            for key in samples[0][0]:
                serial,live = zip(*((x[key],y[key]) for x,y in samples))
                diff = [y-x for x,y in zip(serial,live)]
                mean = statistics.mean(diff)
                half = 3.2*statistics.stdev(diff)/math.sqrt(size)
                margin = {'changes':.12,'associations':.12,'msd':.10}.get(key,.06)
                success = abs(mean)+half < margin
                passed &= success
                values = statistics.mean(serial),statistics.mean(live),mean,mean-half,mean+half,margin
                reports.append('\t'.join([name,key,*(f'{v:.9f}' for v in values),str(int(success))]))
        assert next(rows,None) is None and len(reports)==21
    return '\n'.join(reports)+'\n',passed


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    report,passed = compare(sys.argv[1])
    print(report,end='')
    if not passed:
        raise SystemExit('equivalence not established')
