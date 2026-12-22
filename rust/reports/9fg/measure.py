"""Check all owner files and restart partitions for the eight axial controls."""
from collections import Counter
import csv
import math
from pathlib import Path
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'pbs'))
from domain_fibers import models, tracks, layouts, seeds
from domain_rotation import normal_draws
from domain_rules import table, priority, digest

metrics = 'free dimer retried restored wall proposals bind cross release moved cycle switch empty histories'.split()


def setup(root, case):
    path = root/'input'/case/'start.txt'
    start = {i: tuple(float(row[j:j+8]) for j in (30, 38, 46))
             for i, row in enumerate(path.read_text().splitlines())}
    if case in tracks:
        kinds = 'AARR'
        mobile = [(20., 0., 0.)]*4
        links = {(i, j) for i in (0, 1) for j in (2, 3) if start[i][1:] == start[j][1:]}
        assert len(links) == (4 if case == 'chain' else 2)
    elif case in ('axial_first', 'bulk_first'):
        kinds = 'AR'
        mobile = [(20., 0., 0.), (20.,)*3]
        if case == 'bulk_first':
            mobile.reverse()
        links = {(0, 1)}
    else:
        kinds = 'ARB'
        mobile = [(.2, 0., 0.), (.2, 0., 0.), (4.,)*3]
        links = {(0, 2), (1, 2)}
    assert len(kinds) == len(start)
    d = 40. if case in tracks else (4+.2/3 if kinds == 'ARB' else 20+20/3)
    cutoff = 2+(4*math.sqrt(.2*d) if case in tracks else 3*math.sqrt(.6*d))
    return start, kinds, mobile, links, d, cutoff


def first_votes(seed, initial, kinds, mobile, links, d, cutoff):
    choices = {}
    n = 0
    rate = 300 if kinds == 'ARB' else 988.19
    for i, j in links:
        r = max(math.dist(initial[i], initial[j]), 2)
        if r > cutoff:
            continue
        x = (r-2)/(2*math.sqrt(.1*d))
        if kinds == 'AARR':
            b = rate/(16*math.pi)*math.sqrt(.1/d)
            scale = 1
        else:
            kd = 8*math.pi*d
            b = (1+rate/kd)*math.sqrt(.1*d)/2
            scale = 2/r*rate/(rate+kd)
        prob = scale*(math.erfc(x)-math.exp(b*(2*x+b))*math.erfc(x+b))
        u, p = priority(seed, i, j)
        assert abs(u-prob) > 1e-10
        if u < prob:
            n += 1
            for a, b in [(i, j), (j, i)]:
                choices[a] = min(choices.get(a, (p, b)), (p, b))
    return n, {(i, j) for i, (p, j) in choices.items() if i < j and choices[j] == (p, i)}


def checkpoint(folder, t, seed, ranks, frame, bonds, kinds, links, cutoff):
    path = folder/f'restart-{t}'
    lines = (path/'manifest').read_text().splitlines()
    tag, fp, *spec = lines[0].split()
    assert tag == 'NRDM1' and list(map(int, spec)) == [t, seed, ranks]
    assert len(lines) == ranks+1
    seen, history = set(), {}
    for rank in range(ranks):
        data = (path/f'rank-{rank}.bin').read_bytes()
        assert data[:5] == b'NRDS\x01'
        offset = 5
        def get(fmt):
            nonlocal offset
            row = struct.unpack_from('<'+fmt, data, offset)
            offset += struct.calcsize('<'+fmt)
            return row
        assert get('5Q') == (int(fp), t, seed, ranks, rank)
        while offset < len(data):
            (n,) = get('Q')
            assert n in (1, 2)
            ids = []
            for _ in range(n):
                i, k, *point = get('QQddd')
                assert i not in seen and 'ARB'[k] == kinds[i]
                assert frame[i][:2] == (rank, tuple(point))
                ids.append(i)
                seen.add(i)
            a = ids[0]
            (num,) = get('Q')
            if n == 2:
                assert tuple(ids) in bonds and num == 0
            else:
                assert frame[a][2] == -1
            for _ in range(num):
                b, r, w = get('Qdd')
                assert (a, b) in links and (a, b) not in history
                assert 2 <= r <= cutoff and math.isfinite(w) and w > 0
                history[a, b] = r, w
        assert offset == len(data)
    assert seen == set(frame)
    return sorted(history.items())


def translate(group, last, mobile, draws):
    start = [last[i][1] for i in group]
    wall = False
    disp = []
    for k, points in enumerate(zip(*start)):
        ds = [mobile[i][k] for i in group]
        d = 1/sum(1/u for u in ds) if all(ds) else 0
        delta = math.sqrt(.2*d)*next(draws) if d else 0.
        lo, hi = -20-min(points), 20-max(points)
        while not lo <= delta <= hi:
            wall = True
            delta = 2*(hi if delta > hi else lo)-delta
        disp.append(delta)
    return [[x+y for x, y in zip(p, disp)] for p in start], wall


def segment(root, case, seed, spec, layout):
    start, kinds, mobile, links, d, cutoff = spec
    name, grid, ranks, _, _, first, end, rebalance = layout
    dims = list(map(int, grid.split('x')))
    folder = root/case/str(seed)/name
    frames = {t: {} for t in range(first, end+1)}
    events, logs, expected = [], [], []
    for rank in range(ranks):
        for row in table(folder/f'particles-{rank}.tsv'):
            t, i = int(row['step']), int(row['id'])
            assert i not in frames[t] and kinds[i] == 'ARB'[int(row['kind'])]
            point = tuple(float(row[k]) for k in 'xyz')
            assert all(abs(x) <= 20+1e-11 for x in point)
            if not mobile[i][1]:
                assert point[1:] == start[i][1:]
            frames[t][i] = rank, point, int(row['partner']) if row['partner'] != '-' else -1
        events.append(table(folder/f'events-{rank}.tsv'))
        assert [int(r['step']) for r in events[-1]] == list(frames)
        logs.extend((folder/f'DATA/assoc_dissoc_time_{rank}.dat').read_text().splitlines())
    total = Counter()
    peak = 0.
    states, counts, histories = {}, {}, {}
    crossed, migrated = set(), set()
    last_track = None
    for t, frame in frames.items():
        assert frame.keys() == start.keys()
        if t == 0:
            assert all(frame[i][1:] == (v, -1) for i, v in start.items())
        bonds = {(a, b) for a, (_, _, b) in frame.items() if a < b}
        assert bonds <= links
        owners = Counter()
        for a, (rank, p, b) in frame.items():
            owners[rank] += 1
            if b != -1:
                assert a != b and frame[b][2] == a and frame[b][0] == rank
                assert abs(math.dist(p, frame[b][1])-2) < 1e-10
            if not rebalance:
                anchor = min(a, b) if b >= 0 else a
                x, y, z = [int(n == 2 and v >= 0) for n, v in zip(dims, frame[anchor][1])]
                assert rank == x+dims[0]*(y+dims[1]*z)
        for a, b in links:
            if frame[a][2] == frame[b][2] == -1:
                assert math.dist(frame[a][1], frame[b][1]) >= 2*(1-1e-10)
        total['empty'] += ranks-len(owners)
        def values(field):
            return [int(e[t-first][field]) for e in events]
        assert values('particles') == [owners[k] for k in range(ranks)]
        assert values('dimers') == [sum(frame[i][0] == k for i, _ in bonds) for k in range(ranks)]
        vote, on, cross, off, moved = [sum(values(k)) for k in
                                       ['proposals', 'associations', 'cross', 'releases', 'migrated_dimers']]
        states[t] = [(i, *frame[i][1:]) for i in start]
        if t == end or (t > first and (t%8 == 0 or (folder/f'restart-{t}').is_dir())):
            histories[t] = checkpoint(folder, t, seed, ranks, frame, bonds, kinds, links, cutoff)
        if t == first:
            assert not any([vote, on, cross, off, moved])
            previous = bonds
            continue
        last = frames[t-1]
        counts[t] = vote, on, off
        if t == 1:
            assert (vote, bonds) == first_votes(seed, *spec), (case, seed, vote, bonds, first_votes(seed, *spec))
        assert (on, off) == (len(bonds-previous), len(previous-bonds)) and on <= vote
        assert cross == sum(last[a][0] != last[b][0] for a, b in bonds-previous)
        if not rebalance or t%rebalance:
            assert moved == sum(last[a][0] != frame[a][0] for a, _ in bonds)
        total.update(proposals=vote, cross=cross, bind=on, release=off)
        for event, pairs in [('BREAK', previous-bonds), ('BOND', bonds-previous)]:
            for a, b in pairs:
                expected.append(f'ITR:{t},{event},{kinds[a]},{a},0,{kinds[b]},{b},0')
        for a, b in previous-bonds:
            assert all(last[i][1] == frame[i][1] and frame[i][2] == -1 for i in (a, b))
            total['cycle'] += (a, b) in migrated
            crossed.discard((a, b))
            migrated.discard((a, b))
        for a, b in bonds-previous:
            assert last[a][2] == last[b][2] == -1
            if kinds == 'ARB':
                total['switch'] += last_track is not None and last_track != a
                last_track = a
            if last[a][0] != last[b][0]:
                crossed.add((a, b))
            p, q = last[a][1], last[b][1]
            s = 1-2/math.dist(p, q)
            for k, (u, v) in enumerate(zip(mobile[a], mobile[b])):
                shift = (q[k]-p[k])*s/(u+v) if u+v else 0.
                peak = max(peak, abs(frame[a][1][k]-(p[k]+u*shift)), abs(frame[b][1][k]-(q[k]-v*shift)))
        mobile_groups = list(bonds & previous)
        mobile_groups.extend((i,) for i in frame if last[i][2] == frame[i][2] == -1)
        for group in mobile_groups:
            a = group[0]
            if all(frame[i][1] == last[i][1] for i in group):
                total['restored'] += 1
                continue
            for retry in range(1 if len(group) == 2 else 11):
                pose, wall = translate(group, last, mobile, normal_draws(seed, t, a, retry))
                err = max(math.dist(frame[i][1], p) for i, p in zip(group, pose))
                if err < 1e-11:
                    total['retried'] += retry > 0
                    total['wall'] += wall
                    total['dimer' if len(group) == 2 else 'free'] += 1
                    peak = max(peak, err)
                    break
            else:
                raise AssertionError((case, seed, name, t, group, pose, [frame[i] for i in group], err))
            if len(group) == 2 and last[a][0] != frame[a][0]:
                total['moved'] += 1
                if group in crossed:
                    migrated.add(group)
        previous = bonds
    assert sorted(expected) == sorted(logs), (case, seed, name, expected, logs)
    total['histories'] = sum(map(len, histories.values()))
    assert peak < 1e-11
    return states, counts, histories, total, peak


def matrix(root, out):
    writer = csv.writer(out, delimiter='\t', lineterminator='\n')
    writer.writerow('model seed layout grid ranks threads first last'.split()+metrics+
                    'max_error frames_sha256 events_sha256 histories_sha256 axial_sha256'.split())
    shared, summary = {}, Counter()
    for case in models:
        spec = setup(root, case)
        for seed in seeds:
            ref = ({}, {}, {})
            for layout in layouts:
                name, grid, ranks, threads, _, first, end, _ = layout
                states, counts, histories, total, peak = segment(root, case, seed, spec, layout)
                for dest, src in zip(ref, (states, counts, histories)):
                    for t, val in src.items():
                        assert dest.setdefault(t, val) == val, (case, seed, name, t)
                axial = {t: [(i, xyz[0], b) for i, xyz, b in row] for t, row in states.items()}
                if case in tracks[:3]:
                    key = seed, name
                    val = axial, counts, histories
                    assert shared.setdefault(key, val) == val
                writer.writerow([case, seed, name, grid, ranks, threads, first, end, *(total[k] for k in metrics),
                                 f'{peak:.4e}', *map(digest, [states, counts, histories, axial])])
                summary.update(total)
    assert all(summary[k] > 0 for k in ('free', 'dimer', 'retried', 'bind', 'cross', 'release', 'moved', 'cycle', 'switch'))
    print(summary)


if __name__ == '__main__':
    assert __debug__
    with (Path(sys.argv[2])/'tracks.tsv').open('w') as out:
        matrix(Path(sys.argv[1])/'317906.bcm11', out)
