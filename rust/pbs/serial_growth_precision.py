"""Independent high-precision check of the high-rate growth fixture only."""
import csv
from decimal import Decimal as D, getcontext
from pathlib import Path
import subprocess
import sys
import tempfile

from encounter_reference import weights


getcontext().prec = 70
PI = D('3.1415926535897932384626433832795028841971693993751058209749445923078164')
ROOT = PI.sqrt()


def erf(x):
    # The largest argument is bounded by the encounter cutoff plus 2/L.
    if abs(x) > 6:
        raise ValueError('outside the tested erf range')
    term = total = x
    for n in range(1, 301):
        term *= -x*x/n
        total += term/(2*n+1)
        if abs(term) < D('1e-60'):
            return 2*total/ROOT
    raise ValueError('erf series did not converge')


def erfcx(x):
    # This large-argument expansion is specific to onRate3Dka = 1e7.
    if x < 1000:
        raise ValueError('outside the tested erfcx range')
    term = total = D(1)
    for n in range(1, 14):
        term *= (1-2*n)/(2*x*x)
        total += term
    return total/(ROOT*x)


def association(d, r):
    x = (r-1)/(2*d).sqrt()
    kd = 4*PI*d
    b = (1+10000000/kd)*(d/2).sqrt()
    return (1-erf(x)-(-x*x).exp()*erfcx(x+b))*10000000/(10000000+kd)/r


def corrected(old, current):
    # Evaluate the unsimplified C++ density equations at radius 1 and dt 0.5.
    d0, r0, w0 = old
    d, r, _ = current
    survival = 1-w0*association(d0, r0)
    length = (2*d).sqrt()
    f1 = 1/(2*PI).sqrt()
    f2 = 1/(4*PI*r0*d.sqrt())
    alpha = (1+10000000/(4*PI*d))*d.sqrt()
    a = (r+r0-2)/length
    direct = (-((r-r0)/length)**2).exp()
    image = (-a*a).exp()
    irr = (f1*(direct+image)-alpha*image*erfcx(a+alpha/D(2).sqrt()))*f2/r
    x, y = (r0-1)/length, (r0+1)/length
    norm = 1-4*PI*f1*f2*(d*((-y*y).exp()-(-x*x).exp())+length*ROOT*r0*(erf(y)-erf(x))/2)
    free = f1*f2/r*(direct-(-((r+r0)/length)**2).exp())/norm
    return w0 if abs(irr-free*survival) < D('1e-10') else w0*irr/(free*survival)


def history(path):
    lines = path.read_text().splitlines()
    if not lines[0].startswith('NERDSS-RS 5 '):
        raise ValueError('expected native v5 checkpoint')
    i, = [i for i, line in enumerate(lines) if len(line) == 48 and set(line) <= set('01')]
    count = int(lines[i-1].split()[-1])
    result = {}
    for row in lines[i+1:i+1+count]:
        a, s, b, t, *values = row.split()
        key = ((int(a), int(s)), (int(b), int(t)))
        result[key] = tuple(D.from_float(float(x)) for x in values)
    if len(result) != count:
        raise ValueError('invalid native encounter count')
    return result


def main(run):
    solver = run/'cargo/release/nerdss-rs'
    maximum = D(0)
    with (run/'results.tsv').open() as f:
        expected = sum(int(row['weight_errors']) for row in csv.DictReader(f, delimiter='\t'))
    count = 0
    print('seed', 'step', 'a', 's', 'b', 't', 'cpp', 'rust', 'decimal', 'rust_error',
          'previous_distance', 'previous_weight', 'previous_d', 'distance', 'd', sep='\t')
    for seed in ('1', '17', '123'):
        data = run/seed
        previous = {}
        with tempfile.TemporaryDirectory() as tmp:
            for step in range(1, 201):
                out = Path(tmp)/str(step)
                start = ['-s', seed] if step == 1 else ['-r', snapshot]
                subprocess.run([solver, '-f', data/'model.inp', '--serial-neighbors', *start,
                                '--until', str(step), '--out', out], check=True, stdout=subprocess.DEVNULL,
                               stderr=subprocess.PIPE)
                snapshot = out/'restart.rsdat'
                current = history(snapshot)
                cpp = weights(data/f'RESTARTS/restart{step}.dat', 48)
                for key, values in current.items():
                    if abs(float(values[2])-cpp[key]) <= 1e-12:
                        continue
                    exact = corrected(previous[key], values)
                    error = abs(exact-values[2])
                    maximum = max(maximum, error)
                    count += 1
                    d0, r0, w0 = previous[key]
                    print(seed, step, *key[0], *key[1], cpp[key], float(values[2]), f'{exact:.22g}',
                          float(error), *map(float, (r0, w0, d0, values[1], values[0])), sep='\t')
                previous = current
            if snapshot.read_bytes() != (data/'rust/restart.rsdat').read_bytes():
                raise ValueError('stepwise restart diverged from full run')
    print('outliers', count, 'expected', expected, 'max decimal error', float(maximum), file=sys.stderr)
    if maximum > D('1e-12'):
        raise ValueError('decimal check failed')
    if count != expected:
        raise ValueError('outlier count mismatch')


if __name__ == '__main__':
    main(Path(sys.argv[1]))
