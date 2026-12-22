"""Independent one-site state transitions, owner placement, and keyed motion."""
from collections import Counter
import csv
import hashlib
import math
from pathlib import Path
import shutil
import struct
import subprocess
import sys

variants = ('plain', 'mixed', 'shared', 'always', 'zero')
seeds = (1, 17, 832)
layouts = (
    ('one', '1x1x1', 1, 1, '-', 0, 24, 0),
    ('four', '4x1x1', 4, 1, '-', 0, 24, 0),
    ('balanced', '2x2x1', 4, 1, '-', 0, 24, 3),
    ('hybrid', '1x1x2', 2, 2, '-', 0, 24, 4),
    ('first', '2x1x2', 4, 1, '-', 0, 7, 3),
    ('down', '1x2x1', 2, 2, 'first', 7, 24, 4),
    ('up', '2x2x1', 4, 1, 'one', 8, 24, 2),
    ('still', '1x1x1', 1, 1, 'balanced', 16, 16, 0),
)
types = 'AAAABBBCCCCC'
initial = [0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1]
coordinates = [(0.3*(i-5), (i % 4)-1.5, (i % 3)-1) for i in range(12)]
states = {'A': 'LH', 'C': 'PQ'}
rules = [('C', 1, 1000000, 'return'), ('A', 0, 3000000, 'forward'),
         ('A', 1, 4000000, 'back'), ('C', 0, 2000000, 'forward')]


def parameters(variant):
    for name, state, rate, label in rules:
        if variant == 'always':
            rate = 10**12
        if variant == 'zero':
            rate = 0
        if variant == 'plain':
            label = None
        if variant in ('shared', 'always'):
            label = 'total'
        yield name, state, rate, label


def prepare(root, base):
    folder = root/'input'
    folder.mkdir()
    for name in 'ABC':
        shutil.copy(base/f'{name}.mol', folder)
    coords = ''.join(f'ATOM  {i+1:5} COM    {name} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
                     for i, (name, (x, y, z)) in enumerate(zip(types, coordinates)))
    (folder/'start.txt').write_text(coords)
    for variant in variants:
        text = '''start parameters
    nItr = 25
    timeStep = 0.1
    trajWrite = 1
    timeWrite = 1
    restartWrite = 8
end parameters
start boundaries
    WaterBox = [20,20,20]
end boundaries
start molecules
    A : 2(x~L),2(x~H)
    B : 3
    C : 2(x~P),3(x~Q)
end molecules
start reactions
'''
        for name, state, rate, label in parameters(variant):
            a, b = states[name][state], states[name][1-state]
            text += f'    {name}(x~{a}) -> {name}(x~{b})\n    rate = {rate}\n'
            if label:
                text += f'    observeLabel = {label}\n'
        (folder/f'{variant}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str, row))+'\n' for row in layouts))
    for key, items in [('variants', variants), ('seeds', seeds)]:
        (folder/key).write_text(''.join(f'{item}\n' for item in items))


def stream(seed, t, i, channel, index=0):
    mask = (1 << 64)-1

    def word(x):
        v = (x+0x9e3779b97f4a7c15) & mask
        z = ((v ^ (v >> 30))*0xbf58476d1ce4e5b9) & mask
        z = ((z ^ (z >> 27))*0x94d049bb133111eb) & mask
        return v, z ^ (z >> 31)
    s = seed
    for field in (t, i, index, channel):
        s = word(s)[1] ^ field
    while True:
        s, v = word(s)
        yield (v >> 11)/2**53


def moved(seed, t, i, xyz, sphere=False):
    # The fixture has D=5 and dt=0.1, so the Cartesian scale equals one.
    u = stream(seed, t, i, 2)
    result = []
    for x in xyz:
        while True:
            a, b = 2*next(u)-1, 2*next(u)-1
            r = a*a+b*b
            if 0 < r < 1:
                break
        v = x + a * math.sqrt(-2*math.log(r)/r)
        if not sphere and (v < -10 or v > 10):
            v = 10-abs((v+10) % 40-20)
        result.append(v)
    if sphere:
        r = math.hypot(*result)
        if r > 10:
            assert r < 30
            result = [x*(20-r)/r for x in result]
    return tuple(result)


def reference(variant, seed):
    counters = Counter()
    lookup = {}
    for name, state, rate, label in parameters(variant):
        if label:
            counters.setdefault(label, types.count(name) if state == 1 else 0)
        lookup[name, state] = (-math.expm1(-rate*1e-7), label)
    state = initial.copy()
    xyz = [tuple(round(v, 3) for v in point) for point in coordinates]
    result = [(state.copy(), xyz.copy(), counters.copy(), set())]
    for t in range(1, 25):
        changed = set()
        for i, name in enumerate(types):
            prob, label = lookup.get((name, state[i]), (0, None))
            if next(stream(seed, t, i, 3)) < prob:
                state[i] = 1-state[i]
                changed.add(i)
                if label:
                    counters[label] += 1
            else:
                xyz[i] = moved(seed, t, i, xyz[i])
        result.append((state.copy(), xyz.copy(), counters.copy(), changed))
    return result


def sha(data):
    return hashlib.sha256(data).hexdigest()


def tables(text):
    return list(csv.reader(text.splitlines()))


def clock(text):
    step = float(text)*1e7
    assert abs(step-round(step)) < 1e-8
    return round(step)


def counts(ids, state):
    return [sum(i in ids and state[i] == which for i in bucket)
            for bucket, which in [(range(4), 0), (range(4), 1), (range(4, 7), 0),
                                  (range(7, 12), 0), (range(7, 12), 1)]]


def snapshot(folder, seed, rank_count, step, local, expected):
    base = folder/f'restart-{step}'
    lines = (base/'manifest').read_text().splitlines()
    tag, model, *keys = lines[0].split()
    assert tag == 'NRDM2' and list(map(int, keys)) == [step, seed, rank_count]
    assert len(lines) == rank_count+1
    labels = sorted(expected)
    total = Counter()
    for r, points in enumerate(local):
        packet = (base/f'rank-{r}.bin').read_bytes()
        assert packet[:5] == b'NRDS\x02'
        assert struct.unpack_from('<6Q', packet, 5) == (int(model), step, seed, rank_count, r, len(labels))
        pos = 53
        for label in labels:
            total[label] += struct.unpack_from('<Q', packet, pos)[0]
            pos += 8
        decoded = {}
        while pos < len(packet):
            marker, size, i, kind, x, y, z, state, history = struct.unpack_from('<4Q3d2Q', packet, pos)
            assert (marker, size, history) == (0, 1, 0)
            assert i not in decoded and kind == 'ABC'.index(types[i])
            decoded[i] = (state, (x, y, z))
            pos += 72
        assert decoded == points
    assert total == expected


def verify(folder, reader, variant, seed, name, ranks, first, last, control):
    def read(*args):
        return subprocess.check_output([reader, *map(str, args)], text=True)
    def paths(table):
        return [folder/f'DATA/{table}_time_{r}.dat' for r in range(ranks)]

    frames = {t: [{} for _ in range(ranks)] for t in range(first, last+1)}
    labels = sorted(control[0][2])
    for r in range(ranks):
        with (folder/f'particles-{r}.tsv').open() as f:
            for row in csv.DictReader(f, delimiter='\t'):
                t, i = int(row['step']), int(row['id'])
                assert i not in frames[t][r] and row['partner'] == '-'
                assert types[i] == 'ABC'[int(row['kind'])]
                frames[t][r][i] = int(row['state']), tuple(float(row[k]) for k in 'xyz')
        with (folder/f'events-{r}.tsv').open() as f:
            events = list(csv.DictReader(f, delimiter='\t'))
        assert [int(row['step']) for row in events] == list(frames)
        local = tables(paths('copy_numbers')[r].read_text())
        assert local[0] == ['Time (s)', 'A(x~L)', 'A(x~H)', 'B(x)', 'C(x~P)', 'C(x~Q)']
        assert [clock(row[0]) for row in local[1:]] == list(frames)
        for t, e, data in zip(frames, events, local[1:]):
            assert int(e['particles']) == len(frames[t][r])
            assert all(e[k] == '0' for k in ['dimers', 'associations', 'releases', 'proposals'])
            assert list(map(int, data[1:])) == counts(frames[t][r], control[t][0])
    states = read('domains', '--ranks', ranks, folder)
    (folder/'merged.tsv').write_text(states)
    rows = list(csv.DictReader(states.splitlines(), delimiter='\t'))
    assert [(int(r['step']), int(r['id'])) for r in rows] == [(t, i) for t in frames for i in range(12)]
    actual_counts = read('counts', *paths('copy_numbers'))
    assert [list(map(int, row[1:])) for row in tables(actual_counts)[1:]] == [
        counts(range(12), control[t][0]) for t in frames]
    actual_labels = ''
    if labels:
        actual_labels = read('counts', *paths('observables'))
        samples = tables(actual_labels)
        assert samples[0] == ['Time (s)', *labels]
        assert [(clock(row[0]), list(map(int, row[1:]))) for row in samples[1:]] == [
            (t, [control[t][2][k] for k in labels]) for t in frames if t or len(labels) == 1]
    else:
        assert not any(x.exists() for x in paths('observables'))
    (folder/'counts.csv').write_text(actual_counts)
    (folder/'observations.csv').write_text(actual_labels)
    maximum = 0
    prior = {}
    moves = edits = empty = 0
    saves = {t for t in frames if t == last or (t > first and t % 8 == 0)}
    assert set(folder.glob('restart-*')) == {folder/f'restart-{t}' for t in saves}
    for t, chunks in frames.items():
        assert sorted(i for chunk in chunks for i in chunk) == list(range(12))
        expected, xyz, counters, changed = control[t]
        empty += sum(not rank for rank in chunks)
        if t != first:
            edits += len(changed)
        for r, chunk in enumerate(chunks):
            for i, (value, pos) in chunk.items():
                assert expected[i] == value, (folder, t, i, expected[i], value)
                maximum = max(maximum, math.dist(pos, xyz[i]))
                if i in prior:
                    moves += int(r != prior[i][0])
                    if i in changed:
                        assert pos == prior[i][1]
                prior[i] = r, pos
        if t in saves:
            snapshot(folder, seed, ranks, t, chunks, counters)
    assert maximum < 1e-12, (folder, maximum)
    return [variant, seed, name, ranks, first, last, edits, moves, empty, len(saves), maximum,
            sha(states.encode()), sha(actual_counts.encode()), sha(actual_labels.encode())]


def check(root, reader):
    results = ['variant\tseed\tcase\tranks\tstart\tend\tedits\tmoves\tempty\tsaves\tmax_error\tframes_sha256\tcounts_sha256\tlabels_sha256']
    same = {}
    for variant in variants:
        for seed in seeds:
            control = reference(variant, seed)
            for name, _, n, _, _, first, last, _ in layouts:
                row = verify(root/variant/str(seed)/name, reader, variant, seed, name, n, first, last, control)
                key = variant, seed, first, last
                assert same.setdefault(key, row[-3:]) == row[-3:]
                if variant in ('mixed', 'shared'):
                    assert same['plain', seed, first, last][:2] == row[-3:-1]
                results.append('\t'.join(map(str, row)))
            print(variant, seed, 'ok', flush=True)
    (root/'states.tsv').write_text('\n'.join(results)+'\n')


if __name__ == '__main__':
    {'prepare': prepare, 'check': check}[sys.argv[1]](*map(Path, sys.argv[2:]))
