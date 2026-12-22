"""Reconstruct distributed dimer motion with axis rotations and unequal masses."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import sys

from domain_rules import inputs, layouts, seeds, table, variants, word, write_matrix


sphere_variants = variants + ('slow',)


def prepare(root, fixtures, mode, sphere=False):
    inputs(root, fixtures)
    configure_points(root/'input', mode)
    if sphere:
        for variant in variants:
            path = root/'input'/f'{variant}.inp'
            text = path.read_text()
            wall = 'WaterBox = [40,40,40]'
            assert text.count(wall) == 1
            path.write_text(text.replace(wall, 'isSphere = true\n    sphereR = 18'))
        # The original high rates bind too rapidly to exercise free
        # retries. Keep those inputs as controls and add a slower one.
        slow = (root/'input/three.inp').read_text()
        for rate in ['5e5', '1e6', '2e6']:
            key = 'onRate3Dka = '+rate
            assert slow.count(key) == 1
            slow = slow.replace(key, f'onRate3Dka = {int(float(rate)/1e4)}')
        (root/'input/slow.inp').write_text(slow)
        (root/'input/variants').write_text(''.join(v+'\n' for v in sphere_variants))


def configure_points(dest, mode):
    for kind, mass, dr in [('A', 1, 0.8), ('R', 3, 0.1 if mode == 'both' else 0.)]:
        path = dest/f'{kind}.mol'
        old = 'Dr      = [0.0,0.0,0.0]'
        text = path.read_text()
        assert text.count(old) == 1
        path.write_text(text.replace(old, f'mass = {mass}\nDr = [{dr},{dr},{dr}]'))


def normal_draws(seed, t, a, retry=0):
    state = seed
    for field in (t, a, retry, 2):
        state = word(state)[1] ^ field
    while True:
        state, u = word(state)
        state, v = word(state)
        x, y = (u >> 11)/2**52-1, (v >> 11)/2**52-1
        r2 = x*x+y*y
        if 0 < r2 < 1:
            yield x*math.sqrt(-2*math.log(r2)/r2)


def reflect_sphere(points):
    # Use direct norms and a rigid translation along the most distant
    # point's radius. Both points receive the very same displacement.
    for bounce in range(64):
        p = max(points, key=lambda q: math.hypot(*q))
        r = math.hypot(*p)
        if r <= 18+1e-14:
            return points, bounce
        diff = [2*(r-18)*x/r for x in p]
        points = [[x-d for x,d in zip(q, diff)] for q in points]
    raise AssertionError(points)


def free_step(seed, t, i, before, actual):
    if before == actual:
        return 'fixed', 0, 0.
    for retry in range(11):
        draws = normal_draws(seed, t, i, retry)
        points, wall = reflect_sphere([[x+2*next(draws) for x in before]])
        error = math.dist(points[0], actual)
        if error < 1e-11:
            return 'retry' if retry else 'free', wall, error
    raise AssertionError((seed, t, i, before, actual))


def expected(seed, t, a, b, left, right, mode, sphere=False):
    # D is 20 for both. In the rotational sum a member with Dr=0
    # locks the orientation. Relative drags for 0.8 and 0.1 are 1 to 2.
    dr = 0.1 if b < 4 else (0.8/27 if mode == 'both' else 0.)
    assert a < 4
    frac = 0.5 if b < 4 else 0.75
    stream = normal_draws(seed, t, a)
    bond = [y-x for x, y in zip(left, right)]
    center = [x+frac*d+math.sqrt(2)*next(stream) for x, d in zip(left, bond)]
    for i in range(3):
        angle = math.sqrt(0.2*dr)*next(stream)
        c, s = math.cos(angle), math.sin(angle)
        j, k = (i+1) % 3, (i+2) % 3
        u, v = bond[j], bond[k]
        bond[j], bond[k] = c*u-s*v, s*u+c*v
    if sphere:
        points = [[x+f*d for x, d in zip(center, bond)] for f in (-frac, 1-frac)]
        points, wall = reflect_sphere(points)
        return points, wall, dr
    wall = False
    for i, d in enumerate(bond):
        u, v = -frac*d, (1-frac)*d
        low, high = -20-min(u, v), 20-max(u, v)
        while center[i] < low or center[i] > high:
            wall = True
            center[i] = 2*(low if center[i] < low else high)-center[i]
    return [[x+f*d for x, d in zip(center, bond)] for f in (-frac, 1-frac)], wall, dr


def segment(root, mode, variant, seed, layout, sphere=False):
    label, _, ranks, _, _, start, end, _ = layout
    folder = root/variant/str(seed)/label
    frames = {t: {} for t in range(start, end+1)}
    for rank in range(ranks):
        for row in table(folder/f'particles-{rank}.tsv'):
            t, i = int(row['step']), int(row['id'])
            assert i not in frames[t]
            partner = row['partner']
            frames[t][i] = (rank, tuple(float(row[k]) for k in 'xyz'),
                            int(partner) if partner != '-' else -1)
    count = Counter()
    peak = 0.
    crossed, moved = set(), set()
    last = set()
    for t, frame in frames.items():
        assert sorted(frame) == list(range(8))
        if sphere:
            assert all(math.hypot(*p) <= 18+1e-13 for _, p, _ in frame.values())
        bonds = {(a, b) for a, (_, _, b) in frame.items() if a < b}
        if t > start:
            prev = frames[t-1]
            if sphere:
                for i, (_, point, partner) in frame.items():
                    if partner == prev[i][2] == -1:
                        action, wall, error = free_step(seed, t, i, prev[i][1], point)
                        count[action] += 1
                        count['free_wall'] += wall
                        peak = max(peak, error)
            for a, b in bonds-last:
                if sphere:
                    u, v = (prev[i][1] for i in (a, b))
                    r = (1., 2., 3.5)[int(a >= 4)+int(b >= 4)]
                    contraction = .5*(1-r/math.dist(u, v))
                    for i, x, y in [(a,u,v), (b,v,u)]:
                        pose = [a0+(b0-a0)*contraction for a0,b0 in zip(x,y)]
                        error = math.dist(pose, frame[i][1])
                        assert error < 1e-11
                        peak = max(peak, error)
                if prev[a][0] != prev[b][0]:
                    crossed.add((a, b))
            for a, b in last-bonds:
                count['cycles'] += (a, b) in moved
                crossed.discard((a, b))
                moved.discard((a, b))
                assert all(frame[i][1] == prev[i][1] for i in (a, b))
            for a, b in bonds & last:
                # A release blocked by another free particle is rolled back.
                actual = [frame[i][1] for i in (a, b)]
                before = [prev[i][1] for i in (a, b)]
                if actual == before:
                    assert b >= 4
                    count['restored'] += 1
                    continue
                poses, wall, dr = expected(seed, t, a, b, *before, mode, sphere)
                error = max(map(math.dist, actual, poses))
                assert error < 1e-11, (variant, seed, label, t, a, b, actual, poses)
                peak = max(peak, error)
                count['wall'] += wall
                count['AA' if b < 4 else 'AR' if dr else 'locked'] += 1
                if prev[a][0] != frame[a][0]:
                    count['transfers'] += 1
                    if (a, b) in crossed:
                        moved.add((a, b))
        last = bonds
    names = metrics+extra if sphere else metrics
    return [mode, variant, seed, label, *(count[k] for k in names), f'{peak:.4e}']


metrics = 'AA AR locked wall transfers cycles restored'.split()


extra = 'free retry fixed free_wall'.split()


def verify(root, mode, out, sphere=False):
    names = metrics+extra if sphere else metrics
    total = Counter()
    writer = csv.writer(out, delimiter='\t', lineterminator='\n')
    writer.writerow(['rotation', 'model', 'seed', 'layout', *names, 'max_error'])
    for variant in (sphere_variants if sphere else variants):
        for seed in seeds:
            for layout in layouts:
                row = segment(root, mode, variant, seed, layout, sphere)
                writer.writerow(row)
                total.update(dict(zip(names, row[4:])))
    assert min(total[k] for k in ['AA', 'wall', 'transfers', 'cycles']) > 0, total
    assert (total['AR'] > 0) == (mode == 'both')
    assert (total['locked'] > 0) == (mode == 'one')
    if sphere:
        assert min(total[k] for k in extra if k != 'fixed') > 0
    print(mode, total)


if __name__ == '__main__':
    action, path, fixtures = sys.argv[1:]
    mode = os.environ['ROTATE']
    sphere = os.getenv('SPHERE', '0') == '1'
    root = Path(path)
    assert __debug__ and mode in ('both', 'one')
    if action == 'prepare':
        prepare(root, Path(fixtures), mode, sphere)
    else:
        assert action == 'check'
        write_matrix(root, root/'rules.tsv', sphere_variants if sphere else variants)
        with (root/'rotation.tsv').open('w') as out:
            verify(root, mode, out, sphere)
