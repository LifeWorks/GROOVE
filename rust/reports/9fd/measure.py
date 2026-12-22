"""Reconstruct all pre-existing free measurements after the 9fd comparison."""
from pathlib import Path
import csv
import math
import random
import sys

diffusivities = (1.331, .778)


def serial_uniforms(seed):
    # Give Python's MT19937 the GSL seed expansion. Request whole 32-bit words.
    mt = [seed]
    for i in range(1, 624):
        word = mt[-1]
        mt.append((1812433253*(word ^ (word >> 30))+i) % (1 << 32))
    rng = random.Random(0)
    rng.setstate((3, (*mt, 624), None))
    while True:
        yield rng.getrandbits(32) / 2**32


def distributed_uniforms(seed, t, particle):
    period = 1 << 64
    increment = 0x9e3779b97f4a7c15

    def mix(x):
        x = ((x ^ (x >> 30))*0xbf58476d1ce4e5b9) % period
        x = ((x ^ (x >> 27))*0x94d049bb133111eb) % period
        return x ^ (x >> 31)

    state = seed
    for v in [t, particle, 0, 2]:
        state = mix((state+increment) % period) ^ v
    while True:
        state = (state+increment) % period
        yield (mix(state) >> 11) / 2**53


def normal(source):
    while True:
        x, y = 2*next(source)-1, 2*next(source)-1
        q = x*x+y*y
        if 0 < q < 1:
            return x*math.sqrt(-2*math.log(q)/q)


def initialize(source, mixed):
    # The two random placements precede the coordinate overlay.
    def point(soluble):
        pos = [200*next(source)-100 for _ in range(2)]
        if soluble:
            pos.append(200*next(source)-100)
            for _ in range(4):
                next(source)
        else:
            pos.append(-100.)
        return pos
    a, r = point(mixed), point(False)
    moves = 0
    while math.dist(a, r) < 2:
        r = point(False)
        moves += 1
    return moves


def reconstruct(seed, mixed, serial):
    source = serial_uniforms(seed) if serial else None
    moves = initialize(source, mixed) if serial else 0
    origin = [[-50., 0., 0.] if mixed else [-50., 0.], [50., 0.]]
    trajectories = [p.copy() for p in origin]
    for t in range(1, 11):
        for i, p in enumerate(trajectories):
            draws = source if serial else distributed_uniforms(seed, t, i)
            for axis in range(len(p)):
                p[axis] += math.sqrt(.2*diffusivities[i])*normal(draws)
                assert abs(p[axis]) < 100.
        assert trajectories[1][0]-trajectories[0][0] > 10
    values = [math.dist(x, p)**2/(2*len(p)*d)
              for x, p, d in zip(origin, trajectories, diffusivities)]
    return values, moves


def replay(folder, out):
    write = csv.writer(out, delimiter='\t', lineterminator='\n')
    write.writerow('model method particle seeds initial_moves largest_abs_error mean'.split())
    for name in ['flat', 'combined']:
        with (folder/f'{name}.tsv').open() as f:
            rows = list(csv.reader(f, delimiter='\t'))
        assert len(rows) == 8192
        for method in ['serial', 'distributed']:
            offset = 1 if method == 'serial' else 6
            sums, peak, total = [0., 0.], [0., 0.], 0
            for seed, row in enumerate(rows, 20001):
                assert int(row[0]) == seed
                values, moves = reconstruct(seed, name == 'combined', method == 'serial')
                total += moves
                for i, measured in enumerate(values):
                    error = abs(float(row[i+offset])-measured)
                    if error > 1e-10:
                        raise AssertionError((name, method, seed, i, measured, row[i+offset]))
                    peak[i] = max(peak[i], error)
                    sums[i] += measured
            for i in range(2):
                write.writerow([name, method, 'AR'[i], len(rows), total,
                                f'{peak[i]:.5g}', f'{sums[i]/len(rows):.9f}'])


if __name__ == '__main__':
    assert __debug__
    with (Path(sys.argv[2])/'motion.tsv').open('w') as f:
        replay(Path(sys.argv[1])/'317883.bcm11', f)
