"""Compare a single template with two site states to the two-template control."""
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
from domain_rules import inputs, layouts, seeds, variants, table


def prepare(root, base):
    inputs(root, base)
    target = root/'input'
    (target/'A.mol').write_text((base/'A.mol').read_text()+'\nstate = a~L~H\n')
    (target/'start.txt').write_text((base/'distributed_many.txt').read_text().replace('COM    R','COM    A'))
    for variant in variants:
        path = target/f'{variant}.inp'
        text = path.read_text().replace('A : 4\n    R : 4', 'A : 4(a~L),4(a~H)')
        text = text.replace('A(a', 'A(a~L').replace('R(r', 'A(a~H')
        text = text.replace('timeWrite = 1', 'timeWrite = 1\n    assocDissocWrite = true\n    bondedComplexWrite = 4')
        for sigma, name in [('1.0', 'same'), ('2.0', 'different'), ('3.5', 'same')]:
            text = text.replace(f'sigma = {sigma}', f'sigma = {sigma}\n    observeLabel = {name}')
        path.write_text(text)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def shard(folder, rank, version):
    data = (folder/f'rank-{rank}.bin').read_bytes()
    assert data[:5] == b'NRDS'+bytes([version])
    offset = 5

    def get(fmt):
        nonlocal offset
        values = struct.unpack_from('<'+fmt, data, offset)
        offset += struct.calcsize('<'+fmt)
        return values

    _, step, seed, n, own = get('5Q')
    assert own == rank
    if version == 2:
        assert get('Q') == (0,)
    groups, history = [], []
    while offset < len(data):
        if version == 2:
            assert get('Q') == (0,)
        count, = get('Q')
        assert count in (1, 2)
        group = []
        for _ in range(count):
            i, k, *xyz = get('QQddd')
            assert k == (i//4 if version == 1 else 0)
            if version == 2:
                assert get('Q') == (i//4,)
            group.append((i, xyz))
        groups.append(group)
        for _ in range(get('Q')[0]):
            peer, distance, weight = get('Qdd')
            if version == 2:
                assert get('Q') == (peer//4,)
            history.append((group[0][0], peer, distance, weight))
    assert offset == len(data)
    return step, seed, n, groups, history


def tag(a, b):
    return a//4+b//4


def pair(a, b):
    return (b, a) if tag(a, b) == 1 else (a, b)


def product(k):
    left, right = [('L', 'L'), ('H', 'L'), ('H', 'H')][k]
    return f'A(a~{left}!1).A(a~{right}!1)'


def compare(path, old, reader, variant, seed, layout):
    name, grid, n, threads, source, first, last, period = layout

    def read(*args):
        return subprocess.check_output([reader, *map(str, args)], text=True)

    def merge(kind, stem):
        return read(kind, *(path/f'DATA/{stem}_time_{r}.dat' for r in range(n)))
    frames = {t: {} for t in range(first, last+1)}
    for rank in range(n):
        particles = f'particles-{rank}.tsv'
        events = f'events-{rank}.tsv'
        assert (path/events).read_bytes() == (old/events).read_bytes()
        left, right = table(path/particles), table(old/particles)
        assert len(left) == len(right)
        for x, y in zip(left, right):
            assert x['kind'] == '0'
            x['kind'] = x.pop('state')
            assert x == y, (path, x, y)
            i = int(x['id'])
            frame = frames[int(x['step'])]
            assert i not in frame and int(x['kind']) == i//4
            frame[i] = (rank, None if x['partner'] == '-' else int(x['partner']))
    merged = read('domains', '--ranks', n, path)
    assert len(merged.splitlines()) == len(frames)*8+1
    numbers = merge('counts', 'copy_numbers')
    rows = list(csv.reader(numbers.splitlines()))
    order = {'three': [0, 1, 2], 'reversed': [2, 1, 0], 'sparse': [0, 1]}[variant]
    assert rows[0] == ['Time (s)', 'A(a~L)', 'A(a~H)', *(product(k) for k in order)]
    assert len(rows) == len(frames)+1
    labels = list(csv.reader(merge('counts', 'observables').splitlines()))
    assert labels[0] == ['Time (s)', 'different', 'same']
    hist = merge('histogram', 'histogram_complexes').split('Time (s): ')[1:]
    assert len(hist) == len(frames)
    obs = []
    changes = []
    json_groups = 0
    for offset, (t, frame) in enumerate(frames.items()):
        assert sorted(frame) == list(range(8))
        bound = {(i, j) for i, (rank, j) in frame.items() if j is not None and i < j}
        free = Counter(i//4 for i, (_, j) in frame.items() if j is None)
        types = Counter(tag(*edge) for edge in bound)
        stamp, *cols = rows[offset+1]
        assert int(round(float(stamp)*1e7)) == t
        assert list(map(int, cols)) == [free[0], free[1], *(types[k] for k in order)]
        if t:
            obs.append([stamp, str(types[1]), str(types[0]+types[2])])
        header, *entries = hist[offset].splitlines()
        assert header == stamp
        assert entries == [f'{amount}\tA: {size}. ' for size, amount in [(1,sum(free.values())), (2,len(bound))] if amount]
        if t == last or t > first and t % 4 == 0:
            for r in range(n):
                groups = json.loads((path/f'COMPLEXES/{r}_{t}.json').read_text())
                expected = sorted(edge for edge in bound if frame[edge[0]][0] == r)
                assert len(groups) == len(expected)
                json_groups += len(groups)
                for g, (a,b) in zip(groups, expected):
                    x, y = (1, 0) if tag(a, b) == 1 else (0, 1)
                    assert g['bonds'] == [dict(molindex1=x, molindex2=y, site1='a', site2='a', type=product(tag(a,b)))]
        if offset:
            for action, delta in [('BOND', bound-previous), ('BREAK', previous-bound)]:
                for x, y in sorted(delta):
                    a, b = pair(x,y)
                    changes.append(f'ITR:{t},{action},A,{a},0,A,{b},0')
        previous = bound
    assert labels[1:] == obs
    log = read('changes', '--ranks', n, path)
    assert log.splitlines() == changes
    histories = shards = remote = 0
    for folder in sorted(path.glob('restart-*')):
        prior = old/folder.name
        assert (folder/'manifest').read_text().startswith('NRDM2 ')
        for r in range(n):
            lhs, rhs = shard(folder, r, 2), shard(prior, r, 1)
            assert lhs == rhs
            shards += 1
            histories += len(lhs[-1])
            remote += sum(frames[lhs[0]][b][0] != r for a, b, *_ in lhs[-1])
    for file, text in [('merged.tsv', merged), ('changes.dat', log), ('counts.dat', numbers)]:
        (path/file).write_text(text)
    return [variant, seed, name, n, first, last, len(changes), json_groups, shards, histories, remote,
            sha(merged.encode()), sha(log.encode()), sha(numbers.encode())]


def check(root, reader, control):
    results = ['variant\tseed\tcase\tranks\tfirst\tlast\tchanges\tgroups\tshards\thistories\tremote\tframes_sha256\tchanges_sha256\tcounts_sha256']
    for v in variants:
        for seed in seeds:
            for layout in layouts:
                stem = Path(v)/str(seed)/layout[0]
                row = compare(root/stem, control/stem, reader, v, seed, layout)
                results.append('\t'.join(map(str, row)))
            print(v, seed, 'ok', flush=True)
    (root/'pairs.tsv').write_text('\n'.join(results)+'\n')


if __name__ == '__main__':
    {'prepare': prepare, 'check': check}[sys.argv[1]](*map(Path, sys.argv[2:]))
