"""Independently replay the two distributed P11 trajectories for each seed."""
from collections import Counter
from math import dist, erf, erfc, exp, expm1, pi, sqrt
from pathlib import Path
import csv
import gzip
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'pbs'))
from domain_rotation import normal_draws, word


def uniform(seed, t, channel):
    state = seed
    for item in [t, 0, 1, channel]:
        state = word(state)[1] ^ item
    return (word(state)[1] >> 11)/2**53


def forward(mixed, r, old, *, diffusion=None, rate=988.19):
    # The 1D density is restricted to the allowed half-line. The
    # radial integral uses the outside of a ball instead.
    d = diffusion if diffusion is not None else (20+20/3 if mixed else 40)
    s = sqrt(.4*d)
    cutoff = 2+(1.5*sqrt(6)*s if mixed else 4*sqrt(.2*d))
    if r > cutoff:
        return None
    r = max(2., r)
    kd = 8*pi*d
    b = (1+rate/kd)*s/4 if mixed else rate/(16*pi)*sqrt(.1/d)
    factor = rate/(rate+kd)*2/r if mixed else 1
    x = (r-2)/s
    p = factor*(erfc(x)-exp(b*(2*x+b))*erfc(x+b))
    w = 1.
    if old:
        a, w, prior = old
        y = (a-2)/s
        z = x+y+b
        term = 1-sqrt(pi)*b*exp(z*z)*erfc(z)
        irr = -expm1(-4*x*y)+2*exp(-4*x*y)*term
        if mixed:
            # Integrate the free radial density outside the capture
            # sphere, including both the direct and reflected tails.
            norm = 1-.5*(erfc(y)-erfc((a+2)/s))
            norm += exp(-y*y)*(-expm1(-8*a/s**2))*s/(2*sqrt(pi)*a)
        else:
            norm = .5*(erf(y)+erf((a+2)/s))
        free = -expm1(-4*a*r/s**2)*(1-prior)/norm
        scale = exp(-((r-a)/s)**2)/(4*pi**1.5*s*a*r)
        if not mixed or abs(irr-free)*scale >= 1e-10:
            w *= irr/free
    return r, w, w*p


def trial(seed, mixed, hits, counters):
    # Free displacement and first motion attempts use the same keyed draws.
    n = 3 if mixed else 1
    a, b = ([-.6, 0., 0.], [.6, 0., 1.6]) if mixed else ([-1., 0., 0.], [1., 0., 0.])
    free = [[-50., 0., 0.], [50., 0., 0.]]
    mask = captures = 0
    bound = False
    history = None
    for t in range(1, 11):
        def draws(retry):
            streams = [normal_draws(seed, t, i, retry) for i in range(2)]
            return [[next(stream) if k < dim else 0. for k in range(3)]
                    for stream, dim in zip(streams, (1, n))]
        motion = draws(0)
        free = [[x+2*dx for x, dx in zip(point, delta)] for point, delta in zip(free, motion)]
        assert max(abs(v) for p in free for v in p) < 100
        if bound:
            if uniform(seed, t, 1) < -expm1(-.2):
                bound = False
                counters['release'] += 1
            else:
                dx = sqrt(2)*motion[0][0]
                a[0] += dx
                b[0] += dx
                counters['dimer'] += 1
        else:
            r = dist(a, b)
            history = forward(mixed, r, history)
            if history and uniform(seed, t, 0) < history[2]:
                if history[2] >= 1:
                    hits.writerow(['mixed' if mixed else 'axial', seed, t, *(f'{x:.10f}' for x in history)])
                    counters['certain'] += 1
                bound = True
                history = None
                captures += 1
                counters['bind'] += 1
                scale = 1-2/r
                for k in range(n):
                    shift = (b[k]-a[k])*scale
                    if k == 0:
                        a[k] += shift/2
                        shift /= 2
                    b[k] -= shift
            else:
                for retry in range(11):
                    u, v = motion if retry == 0 else draws(retry)
                    c = [x+2*dx for x, dx in zip(a, u)]
                    e = [x+2*dx for x, dx in zip(b, v)]
                    if dist(c, e) >= 2*(1-1e-10):
                        a, b = c, e
                        counters['retried'] += retry > 0
                        break
                else:
                    counters['restored'] += 1
        assert max(abs(v) for v in a+b) < 100
        if bound:
            mask += 1 << (t-1)
    return ((free[0][0]+50)**2/40, dist(free[1], [50.,0.,0.])**2/(40*n),
            mask, captures, ((a[0]+b[0])/2)**2 if bound else 0.)


def replay(root, hits_file, summary):
    hits, overview = [csv.writer(f, delimiter='\t', lineterminator='\n') for f in (hits_file, summary)]
    hits.writerow('model seed step distance weight threshold'.split())
    events = 'bind release dimer certain retried restored'.split()
    overview.writerow(['model','seeds',*events,'max_error'])
    for mode in ['axial', 'mixed']:
        peak = 0.
        counts = Counter()
        with gzip.open(root/f'{mode}.tsv.gz', 'rt') as src:
            rows = csv.reader(src, delimiter='\t')
            for seed in range(30001, 62769):
                row = next(rows)
                assert len(row) == 11 and int(row[0]) == seed
                expected = trial(seed, mode == 'mixed', hits, counts)
                actual = list(map(float, row[6:]))
                assert actual[2:4] == list(expected[2:4]), (mode,seed,actual,expected)
                peak = max(peak, max(abs(x-y) for x,y in zip(expected,actual)))
                assert peak < 1e-10, (mode, seed, actual, expected, peak)
            assert next(rows, None) is None
        print(mode, counts, peak, flush=True)
        overview.writerow([mode, 32768, *(counts[k] for k in events), f'{peak:.4e}'])


if __name__ == '__main__':
    assert __debug__
    folder = Path(sys.argv[2])
    with (folder/'certain.tsv').open('w') as hits, (folder/'summary.tsv').open('w') as summary:
        replay(Path(sys.argv[1])/'317919.bcm11', hits, summary)
