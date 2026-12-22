"""Replay free motion, radial reflections and all ten-step distributed outcomes."""
from collections import Counter
import csv
import gzip
from math import hypot, sqrt, expm1, dist, sin, cos
from pathlib import Path
import runpy
import sys

here = Path(__file__).resolve().parent
pair = runpy.run_path(str(here.parent/'9fh/measure.py'))
from domain_rotation import normal_draws

fields = 'free_wall contact_wall dimer_wall bind release retries restored certain'.split()


def reflected(points):
    for bounces in range(64):
        point = max(points, key=lambda p: hypot(*p))
        r = hypot(*point)
        if r <= 40+1e-13:
            return points, bounces
        shift = [x*2*(r-40)/r for x in point]
        points = [[x-d for x,d in zip(p,shift)] for p in points]
    raise AssertionError(points)


def free_step(points, seed, t, retry=0):
    proposed = []
    count = 0
    for i,p in enumerate(points):
        stream = normal_draws(seed,t,i,retry)
        result, n = reflected([[x+2*next(stream) for x in p]])
        proposed.extend(result)
        count += n
    return proposed, count


def midpoint(a,b):
    return [(x+y)/2 for x,y in zip(a,b)]


def dimer_step(a,b,seed,t):
    draws = normal_draws(seed,t,0)
    center = [x+sqrt(2)*next(draws) for x in midpoint(a,b)]
    leg = [(y-x)/2 for x,y in zip(a,b)]
    for i in range(3):
        angle = .2*next(draws)
        j,k = (i+1)%3,(i+2)%3
        u,v = leg[j],leg[k]
        leg[j],leg[k] = cos(angle)*u-sin(angle)*v,sin(angle)*u+cos(angle)*v
    return reflected([[x+s*d for x,d in zip(center,leg)] for s in (-1,1)])


def trial(seed, counts):
    start = [[-39.,0.,0.],[39.,0.,0.]]
    initial = [0.,39.75,0.]
    free = start
    a,b = [-1.,39.75,0.],[1.,39.75,0.]
    mask = n = 0
    history = None
    bound = False
    for t in range(1,11):
        free,walls = free_step(free,seed,t)
        counts['free_wall'] += walls
        assert dist(*free) > 2+1.5*sqrt(6)*4
        if bound:
            if pair['uniform'](seed,t,1) < -expm1(-.1):
                counts['release'] += 1
                bound = False
            else:
                (a,b),walls = dimer_step(a,b,seed,t)
                counts['dimer_wall'] += walls
        else:
            r = dist(a,b)
            history = pair['forward'](True,r,history,diffusion=40.,rate=2000.)
            if history and pair['uniform'](seed,t,0) < history[2]:
                counts['certain'] += history[2]>=1
                counts['bind'] += 1
                history = None
                bound = True
                n += 1
                center = midpoint(a,b)
                leg = [(y-x)/r for x,y in zip(a,b)]
                a,b = [[x+s*d for x,d in zip(center,leg)] for s in (-1,1)]
                assert max(hypot(*a),hypot(*b)) <= 40+1e-12
            else:
                for retry in range(11):
                    points,walls = free_step([a,b],seed,t,retry)
                    if dist(*points) >= 2*(1-1e-10):
                        a,b = points
                        counts['contact_wall'] += walls
                        counts['retries'] += retry
                        break
                else:
                    counts['restored'] += 1
        if bound:
            mask += 1 << (t-1)
    values = [dist(x,y)**2/120 for x,y in zip(free,start)]
    values += [mask,n,dist(midpoint(a,b),initial)**2/54 if bound else 0.]
    values += [(40-hypot(*p))/sqrt(40) for p in free]
    values += [(40-hypot(*midpoint(a,b)))/sqrt(18) if bound else 0.]
    values += [(y-x)/2 if bound else 0. for x,y in zip(a,b)]
    return values


def replay(path, out):
    counts = Counter()
    peak = 0.
    with gzip.open(path,'rt') as src:
        rows = csv.reader(src,delimiter='\t')
        for seed in range(70001,86385):
            row = next(rows)
            assert int(row[0]) == seed and len(row)==23
            actual = list(map(float,row[12:]))
            expected = trial(seed,counts)
            assert actual[2:4] == expected[2:4], (seed,actual,expected)
            peak = max(peak, max(abs(x-y) for x,y in zip(actual,expected)))
            assert peak < 1e-10, (seed,actual,expected,peak)
        assert next(rows,None) is None
    print(counts, peak)
    w = csv.writer(out,delimiter='\t',lineterminator='\n')
    w.writerow(['seeds',*fields,'max_error'])
    w.writerow([16384,*(counts[k] for k in fields),f'{peak:.4e}'])


if __name__ == '__main__':
    assert __debug__
    with (Path(sys.argv[2])/'summary.tsv').open('w') as out:
        replay(Path(sys.argv[1])/'317944.bcm11/sphere.tsv.gz',out)
