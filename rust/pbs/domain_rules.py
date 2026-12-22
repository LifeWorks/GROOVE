"""Independent P9 checks for two symmetric rules competing with a heterodimer."""
from collections import Counter
import csv
import hashlib
from itertools import combinations
import math
from pathlib import Path
import shutil
import struct
import sys

variants = ('three', 'reversed', 'sparse')
seeds = (1, 17, 123, 832)
layouts = (
    ('one', '1x1x1', 1, 1, '-', 0, 32, 0),
    ('two', '2x1x1', 2, 1, '-', 0, 32, 0),
    ('four', '2x2x1', 4, 1, '-', 0, 32, 0),
    ('yz', '1x2x2', 4, 1, '-', 0, 32, 0),
    ('hybrid', '1x1x2', 2, 2, '-', 0, 32, 0),
    ('balanced', '2x2x1', 4, 1, '-', 0, 32, 3),
    ('first', '2x2x1', 4, 1, '-', 0, 1, 0),
    ('down', '2x1x1', 2, 2, 'first', 1, 32, 0),
    ('serial', '1x1x1', 1, 1, 'balanced', 8, 32, 0),
    ('up', '2x1x2', 4, 1, 'two', 16, 32, 0),
    ('same', '2x2x1', 4, 1, 'four', 24, 32, 0),
)


def inputs(root, fixtures):
    dest = root/'input'
    dest.mkdir()
    for name in ('A.mol', 'R.mol'):
        shutil.copy(fixtures/name, dest)
    text = (fixtures/'distributed_many.inp').read_text()
    head, rest = text.split('start reactions\n')
    blocks = rest.split('end reactions')[0].strip('\n').split('\n\n')
    assert len(blocks) == 3
    for variant, records in zip(variants, (blocks, blocks[::-1], blocks[:2])):
        (dest/f'{variant}.inp').write_text(head+'start reactions\n'+'\n\n'.join(records)+'\nend reactions\n')
    assert (dest/'three.inp').read_text() == text
    (dest/'layouts').write_text(''.join(' '.join(map(str, row))+'\n' for row in layouts))
    for key, items in [('variants', variants), ('seeds', seeds)]:
        (dest/key).write_text(''.join(f'{item}\n' for item in items))


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def key(a, b):
    return int(a >= 4)+int(b >= 4)


def word(s):
    mask = (1 << 64)-1
    s = (s+0x9e3779b97f4a7c15) & mask
    x = ((s ^ (s >> 30))*0xbf58476d1ce4e5b9) & mask
    x = ((x ^ (x >> 27))*0x94d049bb133111eb) & mask
    return s, x ^ (x >> 31)


def priority(seed, a, b):
    # Independent evaluation of the first-step probability and owner vote.
    state = seed
    for field in (1, a, b, 0):
        state = word(state)[1] ^ field
    state, sample = word(state)
    return (sample >> 11) / 2**53, word(state)[1]


def first_votes(initial, seed, radii, slow=False):
    choices = {}
    proposals = 0
    for a, b in combinations(range(8), 2):
        kind = key(a, b)
        if kind >= len(radii):
            continue
        sigma = radii[kind]
        distance = max(math.dist(initial[a], initial[b]), sigma)
        if distance >= sigma+1.5*math.sqrt(6)*4:
            continue
        rate = [1e6, 1e6, 4e6][kind]
        if slow:
            rate /= 10000
        kd = 4 * math.pi * 40 * sigma
        x = (distance-sigma)/4
        y = x + (1+rate/kd)*2/sigma
        if slow:
            tail = math.exp(y*y)*math.erfc(y)
        else:
            # Four terms of erfcx's large-y series suffice here.
            assert y > 500
            q = 0.5/(y*y)
            tail = (1-q+3*q**2-15*q**3)/(y*math.sqrt(math.pi))
        prob = rate/(kd+rate)*sigma/distance*(math.erfc(x)-math.exp(-x*x)*tail)
        draw, p = priority(seed, a, b)
        assert abs(draw-prob) > 1e-10
        if draw < prob:
            proposals += 1
            for i, j in [(a, b), (b, a)]:
                choices[i] = min(choices.get(i, (p, j)), (p, j))
    bonds = {(a, b) for a, (p, b) in choices.items() if a < b and choices[b] == (p, a)}
    if not slow:
        assert len(bonds) < proposals
    return proposals, bonds


def shard(root, step, seed, ranks, owners, positions, bonds, radii, cutoffs):
    folder = root/f'restart-{step}'
    lines = (folder/'manifest').read_text().splitlines()
    tag, fingerprint, *spec = lines[0].split()
    assert tag == 'NRDM1' and list(map(int, spec)) == [step, seed, ranks]
    assert len(lines) == ranks+1
    seen, history = set(), {}
    for rank in range(ranks):
        data = (folder/f'rank-{rank}.bin').read_bytes()
        assert data[:5] == b'NRDS\x01'
        offset = 5
        def get(fmt):
            nonlocal offset
            items = struct.unpack_from('<'+fmt, data, offset)
            offset += struct.calcsize('<'+fmt)
            return items
        assert get('5Q') == (int(fingerprint), step, seed, ranks, rank)
        while offset < len(data):
            (count,) = get('Q')
            assert count in (1, 2)
            ids = []
            for _ in range(count):
                i, k, *pose = get('QQddd')
                assert i not in seen and owners[i] == rank and k == i//4
                assert tuple(pose) == positions[i]
                ids.append(i)
                seen.add(i)
            a = ids[0]
            (records,) = get('Q')
            if count == 2:
                assert tuple(ids) in bonds and records == 0
            for _ in range(records):
                b, distance, weight = get('Qdd')
                assert a < b < 8 and (a, b) not in history
                radius = radii[key(a, b)]
                assert radius <= distance < cutoffs[key(a, b)]
                assert math.isfinite(weight) and weight > 0
                history[a, b] = (distance, weight)
        assert offset == len(data)
    assert seen == set(range(8))
    return sorted(history.items())


def digest(items):
    return hashlib.sha256(repr(items).encode()).hexdigest()


def inspect(root, variant, seed, layout, geometry=None):
    tag, grid, ranks, threads, source, start, end, rebalance = layout
    folder = root/variant/str(seed)/tag
    dims = list(map(int, grid.split('x')))
    assert math.prod(dims) == ranks
    if geometry is None:
        radii = {0: 1., 1: 2.}
        if variant != 'sparse':
            radii[2] = 3.5
        cutoffs = {k: r+1.5*math.sqrt(6)*4 for k, r in radii.items()}
    else:
        radii, cutoffs = geometry
    cutoff = max(cutoffs.values())
    frames = {t: {} for t in range(start, end+1)}
    events = []
    traffic = []
    for rank in range(ranks):
        for row in table(folder/f'particles-{rank}.tsv'):
            t, i = int(row['step']), int(row['id'])
            assert i not in frames[t] and int(row['kind']) == i//4
            frames[t][i] = (rank, tuple(float(row[k]) for k in 'xyz'), row['partner'])
        events.append(table(folder/f'events-{rank}.tsv'))
        traffic.append(table(folder/f'traffic-{rank}.tsv'))
        assert [int(r['step']) for r in events[-1]] == list(frames)
        assert [int(r['step']) for r in traffic[-1]] == list(frames)[1:]
    states, counts, histories = {}, {}, {}
    totals = Counter()
    previous, last = set(), {}
    for t, frame in frames.items():
        assert sorted(frame) == list(range(8))
        owners = {i: f[0] for i, f in frame.items()}
        positions = {i: f[1] for i, f in frame.items()}
        bonds = set()
        ghost = [0]*ranks
        for i, (rank, point, peer) in frame.items():
            assert all(abs(x) <= 20+1e-10 for x in point)
            anchor = i
            if peer != '-':
                j = int(peer)
                assert i != j and frame[j][2] == str(i) and owners[j] == rank
                assert math.isclose(math.dist(point, positions[j]), radii[key(i, j)], abs_tol=1e-9)
                anchor = min(i, j)
                bonds.add((anchor, max(i, j)))
            if not rebalance:
                x, y, z = [int(n == 2 and v >= 0) for n, v in zip(dims, positions[anchor])]
                assert rank == x+dims[0]*(y+dims[1]*z)
                for dst in range(ranks):
                    cells = (dst%dims[0], dst//dims[0]%dims[1], dst//(dims[0]*dims[1]))
                    if dst != rank and all(n == 1 or v*(2*k-1) >= -cutoff
                                           for n, k, v in zip(dims, cells, point)):
                        ghost[dst] += 1
        for a, b in combinations(range(8), 2):
            rule = key(a, b)
            if rule in radii and frame[a][2] == frame[b][2] == '-':
                assert math.dist(positions[a], positions[b]) >= radii[rule]-1e-9
        def values(k):
            return [int(e[t-start][k]) for e in events]
        assert values('particles') == [list(owners.values()).count(k) for k in range(ranks)]
        assert values('dimers') == [sum(owners[i] == k for i, _ in bonds) for k in range(ranks)]
        if not rebalance:
            assert values('ghosts') == ghost
        props, on, cross, off, moved = [
            sum(values(k)) for k in ('proposals', 'associations', 'cross', 'releases', 'migrated_dimers')]
        if t == start:
            assert not any([props, on, cross, off, moved])
        else:
            formed, released = bonds-previous, previous-bonds
            assert (on, off) == (len(formed), len(released)) and on <= props
            assert cross == sum(last[i] != last[j] for i, j in formed)
            assert all(key(a, b) != 0 for a, b in released)
            if t == 1 and geometry is None:
                assert (props, bonds) == first_votes({i:r[1] for i,r in frames[0].items()}, seed, radii, variant == 'slow')
            if not rebalance or t % rebalance != 0:
                assert moved == sum(last[i] != owners[i] for i, _ in bonds)
            for k in range(ranks):
                tr = traffic[k][t-start-1]
                assert int(tr['after']) == values('particles')[k]
                assert int(tr['rounds']) == 4+2*int(tr['flags'])
                assert int(tr['flags']) >= 1
            counts[t] = (props, on, off)
            totals.update(['AA AR RR'.split()[key(a, b)] for a, b in formed])
            totals.update(proposals=props, cross=cross, releases=off, migrations=moved)
        states[t] = [(i, frame[i][1], frame[i][2]) for i in range(8)]
        if t == end or (t > start and t%8 == 0):
            histories[t] = shard(folder, t, seed, ranks, owners, positions, bonds, radii, cutoffs)
        previous, last = bonds, owners
    totals['histories'] = sum(map(len, histories.values()))
    return states, counts, histories, totals


def matrix(root, cases=variants, geometry=None):
    keys = 'proposals AA AR RR cross releases migrations histories'.split()
    baselines = {}
    for variant in cases:
        for seed in seeds:
            for layout in layouts:
                label, grid, ranks, threads, _, first, end, _ = layout
                data = inspect(root, variant, seed, layout, geometry)
                states, events, histories, totals = data
                if label == 'one':
                    if variant == 'reversed':
                        assert data == baselines[cases[0], seed]
                    baselines[variant, seed] = data
                full = baselines[variant, seed]
                for actual, expected in zip(data[:3], full[:3]):
                    for t, frame in actual.items():
                        if t in expected:
                            assert expected[t] == frame, (variant, seed, label, t)
                        else:
                            assert label == 'first' and t == 1
                yield [variant, seed, label, grid, ranks, threads, first, end,
                       *(totals[k] for k in keys), digest(states), digest(events), digest(histories)]


def write_matrix(root, file, cases=variants, geometry=None):
    with file.open('w') as out:
        writer = csv.writer(out, delimiter='\t', lineterminator='\n')
        writer.writerow('model seed layout grid ranks threads first last proposals AA AR RR cross releases migrations histories frames_sha256 events_sha256 histories_sha256'.split())
        for row in matrix(root, cases, geometry):
            writer.writerow(row)
            out.flush()


if __name__ == '__main__':
    action, directory, source = sys.argv[1:]
    assert __debug__ and action in ('prepare', 'check')
    if action == 'prepare':
        inputs(Path(directory), Path(source))
    else:
        write_matrix(Path(directory), Path(directory)/'rules.tsv')
