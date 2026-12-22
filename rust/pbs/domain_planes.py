"""Check pure planar and mixed-dimensional moves independently of MPI ownership."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import sys

from domain_rules import inputs, key, layouts, seeds, table, write_matrix
from domain_rotation import normal_draws

cases = ('full', 'reversed', 'slow')
diffusion = (1.331, .778)
metrics = 'free retried bind release dimer cross transfer cycle wall empty restored'.split()


def prepare(root, fixtures, mode):
    inputs(root, fixtures)
    dest = root/'input'
    configure_points(dest, mode)
    write_cases(dest, fixtures, mode)


def configure_points(dest, mode):
    for kind, d in zip('AR', diffusion):
        path = dest/f'{kind}.mol'
        s = path.read_text()
        plane = mode == 'flat' or kind == 'R'
        item = f'D = [{d},{d},{0 if plane else d}]'
        if plane:
            item += '\nisLipid = true'
        old = 'D       = [20.0,20.0,20.0]'
        assert s.count(old) == 1
        path.write_text(s.replace(old, item))


def write_cases(dest, fixtures, mode):
    text = (fixtures/f'distributed_{mode}.inp').read_text()
    head, rest = text.split('start reactions\n')
    if mode == 'flat':
        blocks = rest.split('end reactions')[0].strip().split('\n\n')
        assert len(blocks) == 3
        reverse = head+'start reactions\n'+'\n\n'.join(blocks[::-1])+'\nend reactions\n'
    else:
        reverse = text.replace('R(r) + A(a)', 'A(a) + R(r)').replace('R(r!1).A(a!1)', 'A(a!1).R(r!1)')
    slow = text
    for k in [200, 400, 600]:
        slow = slow.replace(f'onRate3Dka = {k}', f'onRate3Dka = {k//10}')
    assert len({text, reverse, slow}) == 3
    for label, model in zip(cases, [text, reverse, slow]):
        (dest/f'{label}.inp').write_text(model)
    (dest/'variants').write_text(''.join(k+'\n' for k in cases))


def geometry(mode):
    if mode == 'combined':
        d = diffusion[0]+2*diffusion[1]/3
        return {1: 2.}, {1: 2+3*math.sqrt(6*d*.1)}
    radii = {0: 1., 1: 2., 2: 3.5}
    cutoffs = {k: r+7*math.sqrt(.1*d) for (k, r), d in zip(radii.items(), [2.66, 2.11, 1.56])}
    return radii, cutoffs


def mobilities(i, mode):
    d = diffusion[i//4]
    return [d, d, d if mode == 'combined' and i < 4 else 0.]


def capture(a, b, coords, mode, radius):
    x, y = coords[a], coords[b]
    scale = 1-radius/math.dist(x, y)
    expected = [list(x), list(y)]
    for i, (u, v) in enumerate(zip(mobilities(a, mode), mobilities(b, mode))):
        if u+v:
            shift = (y[i]-x[i])*scale/(u+v)
            expected[0][i] += shift*u
            expected[1][i] -= shift*v
    return expected


def move(ids, coords, mode, draws):
    start = [coords[i] for i in ids]
    d = mobilities(ids[0], mode)
    if len(ids) == 2:
        # Dimer mobilities rounded to the nearest 0.01. The A-R value
        # before rounding is about 0.491. All contain a planar member.
        xy = [0.67, 0.49, 0.39][key(*ids)]
        d = [xy, xy, 0.]
    wall = False
    disp = []
    for axis, points in enumerate(zip(*start)):
        delta = math.sqrt(.2*d[axis])*next(draws) if d[axis] else 0.
        lo, hi = -20-min(points), 20-max(points)
        while not lo <= delta <= hi:
            wall = True
            delta = 2*(hi if delta > hi else lo)-delta
        disp.append(delta)
    return [[x+y for x, y in zip(p, disp)] for p in start], wall


def segment(root, mode, variant, seed, layout):
    label, _, ranks, _, _, first, end, _ = layout
    folder = root/variant/str(seed)/label
    frames = {t: {} for t in range(first, end+1)}
    for rank in range(ranks):
        for row in table(folder/f'particles-{rank}.tsv'):
            t, i = int(row['step']), int(row['id'])
            point = tuple(float(row[k]) for k in 'xyz')
            assert i not in frames[t]
            if mode == 'flat' or i >= 4:
                assert point[2] == -20.
            frames[t][i] = rank, point, int(row['partner']) if row['partner'] != '-' else -1
    radii, _ = geometry(mode)
    total = Counter()
    peak = 0.
    crossed, moved = set(), set()
    previous = set()
    for t, frame in frames.items():
        assert sorted(frame) == list(range(8))
        total['empty'] += ranks-len({row[0] for row in frame.values()})
        bonds = {(a,b) for a, (_, _, b) in frame.items() if a < b}
        if t == first:
            previous = bonds
            continue
        last = frames[t-1]
        positions = {i: v[1] for i, v in last.items()}
        for a, b in previous-bonds:
            assert all(last[i][1] == frame[i][1] and frame[i][2] == -1 for i in (a, b))
            total['release'] += 1
            total['cycle'] += (a, b) in moved
            crossed.discard((a,b))
            moved.discard((a,b))
        for a, b in bonds-previous:
            assert last[a][2] == last[b][2] == -1
            pair = capture(a, b, positions, mode, radii[key(a,b)])
            err = max(math.dist(frame[i][1], p) for i, p in zip((a,b), pair))
            assert err < 1e-11, (variant, seed, label, t, a, b, pair, err)
            peak = max(peak, err)
            total['bind'] += 1
            if last[a][0] != last[b][0]:
                total['cross'] += 1
                crossed.add((a,b))
        mobile = list(bonds & previous)
        mobile.extend((i,) for i in range(8) if frame[i][2] == last[i][2] == -1)
        for ids in mobile:
            if all(frame[i][1] == positions[i] for i in ids):
                total['restored'] += 1
                continue
            a = ids[0]
            for retry in range(1 if len(ids) == 2 else 11):
                pose, wall = move(ids, positions, mode, normal_draws(seed, t, a, retry))
                err = max(math.dist(frame[i][1], p) for i, p in zip(ids, pose))
                if err < 1e-11:
                    total['retried'] += int(retry > 0)
                    total['wall'] += wall
                    total['dimer' if len(ids) == 2 else 'free'] += 1
                    peak = max(peak, err)
                    break
            else:
                raise AssertionError((variant, seed, label, t, ids, pose, [frame[i] for i in ids], err))
            if len(ids) == 2 and last[a][0] != frame[a][0]:
                total['transfer'] += 1
                if ids in crossed:
                    moved.add(ids)
        previous = bonds
    return [mode, variant, seed, label, *(total[k] for k in metrics), f'{peak:.4e}']


def verify(root, mode, file):
    total = Counter()
    writer = csv.writer(file, delimiter='\t', lineterminator='\n')
    writer.writerow(['mode', 'model', 'seed', 'layout', *metrics, 'max_error'])
    for variant in cases:
        for seed in seeds:
            for layout in layouts:
                row = segment(root, mode, variant, seed, layout)
                writer.writerow(row)
                total.update(dict(zip(metrics, row[4:])))
    print(mode, total)
    assert all(total[k] > 0 for k in ['bind', 'dimer', 'release', 'cross', 'transfer', 'cycle', 'empty'])
    assert total['free'] > 0


if __name__ == '__main__':
    action, directory, fixtures = sys.argv[1:]
    root = Path(directory)
    mode = os.environ['PLANES']
    assert __debug__ and mode in ('flat', 'combined')
    if action == 'prepare':
        prepare(root, Path(fixtures), mode)
    else:
        assert action == 'check'
        write_matrix(root, root/'rules.tsv', cases, geometry(mode))
        with (root/'motion.tsv').open('w') as out:
            verify(root, mode, out)
