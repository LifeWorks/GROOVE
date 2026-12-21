"""Decode all ten updates and test the prespecified 32 paired intervals."""
import csv
import math
from pathlib import Path
import statistics
import struct
import sys

size = 8192
cases = ('Free','Bound','Mixed')
margins = {'births':.15,'removed':.15,'mean_live':.12,'live':.15,
           'associations':.12,'msd':.10}


def distance(word):
    number, = struct.unpack('<d',struct.pack('<Q',word))
    assert 0 <= number < math.inf
    return number


def snapshot(word):
    assert 0 <= word < 1<<60
    frame = {}
    for i in range(12):
        field = (word >> (5*i)) & 31
        if field:
            assert field & 1
            frame[i] = (field >> 1)-1
    assert 0 in frame and 1 in frame
    for i,j in frame.items():
        if j>=0:
            assert i!=j and frame[j]==i and (i<2)==(j<2)
    return frame


def outcomes(case,raw):
    old = {0:-1,1:-1}
    limit = 2
    live, dimers, children = [], [], []
    for word in raw[:10]:
        frame = snapshot(word)
        new = frame.keys()-old.keys()
        if new:
            assert new=={limit} and frame[limit]==-1
            assert case=='Mixed' or (case=='Bound')==(old[0]==1)
            limit += 1
        assert all(old[i]==-1 for i in old.keys()-frame.keys())
        live.append(len(frame)-2)
        dimers.append(int(frame[0]==1))
        children.append(sum(i>=2 and i<j for i,j in frame.items()))
        old=frame
    results = {
        'first': live[0],
        'ever': int(limit>2),
        'births': limit-2,
        'removed': limit-2-live[-1],
        'mean_live': sum(live)/10,
        'live': live[-1],
        'dimer_mean': sum(dimers)/10,
        'dimer_last': dimers[-1],
        'associations': sum(x<y for x,y in zip([0]+dimers,dimers)),
        'msd': (distance(raw[10])+distance(raw[11]))/60,
    }
    if case=='Mixed':
        results['child_dimer_any'] = int(any(children))
        results['child_dimers'] = children[-1]
    else:
        assert not any(children)
    return results


def compare(file):
    reports = ['case\tmetric\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass']
    passed = True
    with Path(file).open() as f:
        rows = csv.reader(f,delimiter='\t')
        for name in cases:
            samples = []
            for seed in range(20001,20001+size):
                case, i, *fields = next(rows)
                assert case == name and int(i)==seed and len(fields)==24
                sample = list(map(int,fields))
                samples.append((outcomes(name,sample[:12]),outcomes(name,sample[12:])))
            for key in samples[0][0]:
                serial,live = zip(*((x[key],y[key]) for x,y in samples))
                diff = [y-x for x,y in zip(serial,live)]
                mean = statistics.mean(diff)
                half = 3.3*statistics.stdev(diff)/math.sqrt(size)
                margin = margins.get(key,.06)
                success = abs(mean)+half < margin
                passed &= success
                values = statistics.mean(serial),statistics.mean(live),mean,mean-half,mean+half,margin
                reports.append('\t'.join([name,key,*(f'{v:.9f}' for v in values),str(int(success))]))
        assert next(rows,None) is None and len(reports)==33
    return '\n'.join(reports)+'\n',passed


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    report,passed = compare(sys.argv[1])
    print(report,end='')
    if not passed:
        raise SystemExit('equivalence not established')
