"""Verify mixed point exchange, separate missing ID history from output changes."""
from collections import Counter
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
initial = 'e6a8ff7043d378bf6785006f94c6e0d37fe5d3fe'
fixed = '5895e8e032534d3d4277949e8ce52e82e3c778b4'
driver = '0f47ec9fabb2b0a6c084326c7a87adc006ea3ce7'


def table(path, sep=','):
    with path.open() as f:
        return list(csv.reader(f, delimiter=sep))


def check():
    cases = table(here/'population.tsv', '\t')[1:]
    names = {f'{kind}-{style}-{seed}'
             for kind in ('source', 'sink', 'both', 'parent', 'birthU', 'birthP', 'lossU', 'lossP')
             for style in ('events', 'separate', 'shared', 'first') for seed in (1, 3, 123, 207)}
    final = {}
    for row in cases:
        name = row[0]
        names.remove(name)
        assert name.endswith('-'+row[1]) and row[2] == '10'
        assert (row[3] == 'diff') == name.startswith(('birthP-', 'lossU-', 'lossP-'))
        assert row[4:8] == ['same']*4 and set(row[12:14]) <= {'36', '37'}
        assert re.fullmatch('[a-f0-9]{64}', row[-1])
        final[name] = row[-1]
    assert not names
    rows = table(here/'exchange.tsv', '\t')[1:]
    want = {(n, str(i)) for n in final for i in (1, 4, 9)}
    original = Counter()
    for row in rows:
        want.remove(tuple(row[:2]))
        assert row[2:7] == ['0'] + ['same']*4
        assert row[7:11] == ['0'] + ['same']*3 and row[11] in ('same', 'diff')
        assert row[17:25] == (['0'] + ['same']*3)*2 and row[25:] == ['same']*5
        kind = row[0].split('-')[0]
        if row[12] != '0':
            assert row[12:17] == ['1'] + ['-']*4 and kind == 'birthP'
            original['birthP rejection'] += 1
        elif row[12:17] != row[7:12]:
            assert kind in ('lossU', 'lossP') and row[14:17] == ['diff']*3
            assert row[13] in ('diff', 'same')
            original[kind] += 1
        else:
            original['agree'] += 1
    assert not want and sum(r[11] == 'same' for r in rows) == 84
    assert original == {'agree': 268, 'birthP rejection': 40, 'lossU': 28, 'lossP': 48}
    print('384 splits, stock restart outcomes', dict(original))
    return rows, final


def difference(a, b, kind):
    if a == b:
        return 'exact', 0.
    x, y = a.splitlines(), b.splitlines()
    u, v = x[1].split(), y[1].split()
    assert u[:4]+u[5:] == v[:4]+v[5:] and x[2] == y[2]
    count = int(u[2])
    changes = set()
    if u[4] != v[4]:
        changes.add('ids')
    delta = 0.
    kinds = []
    for i in range(3, count+3):
        p, q = x[i].split(), y[i].split()
        assert p[1] == q[1] and p[5:] == q[5:]
        kinds.append(int(p[1]))
        if p[0] != q[0]:
            changes.add('ids')
        if p[2:5] != q[2:5]:
            changes.add('centers')
        for s, t in zip(p[2:5], q[2:5]):
            delta = max(delta, abs(float(s)-float(t)))

    def order(lines):
        tail = lines[3+count:]
        if lines[0].split()[1] == b'37':
            slots = list(map(int, tail.pop().split()))
            assert sorted(slots) == list(range(count))
        else:
            slots = list(range(count))
        return tail, slots

    labels, left = order(x)
    other, right = order(y)
    assert labels == other
    if left != right:
        assert kind in ('both', 'sink', 'lossU', 'lossP')
        removable = int(kind.startswith('loss'))
        assert [s for s in left if kinds[s] == removable] == [s for s in right if kinds[s] == removable]
        changes.add('order')
    assert changes and delta <= 1e-12, (kind, delta, changes)
    return '+'.join(sorted(changes)), delta


def job(root, n, revision, *prefix):
    path = root/f'{n}.bcm11'
    log = (path/'job.log').read_text().splitlines()
    assert log[:1+len(prefix)] == ['Testing '+revision, *prefix] and log[-1] == 'exit=0'
    return path


def stream(folder, step):
    data = (folder/'RESTARTS'/f'rng_state{step}').read_bytes()
    assert len(data) == 5000
    return data[:4996]


def verify(root, rows, final):
    for n, count in [(317246, 600), (317247, 511)]:
        log = (job(root, n, initial)/'job.log').read_text()
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == count
    for n, rev in [(317249, initial), (317252, fixed)]:
        path = job(root, n, rev, 'Driver '+driver, 'Source 317233.bcm11', 'Adjusted 317234.bcm11')
        for file in ('exchange.tsv', 'population.tsv'):
            assert (path/file).read_bytes() == (here/file).read_bytes()
    ref = root/'317234.bcm11'
    delta = 0.
    changes, placement = Counter(), Counter()
    for row in rows:
        case, split = row[0], int(row[1])
        base = path/case
        full = base/'full'
        state = (full/'restart.rsdat').read_bytes()
        kind = case.split('-')[0]
        labels = table(full/'observables_time.dat')
        counts = table(full/'copy_numbers_time.dat')
        assert hashlib.sha256(state).hexdigest() == final[case]
        assert (base/'export/restart.rsdat').read_bytes() == (base/'last/restart.rsdat').read_bytes() == state
        for name, source in [('reload', base/'export'), ('incoming', ref/case), ('original', root/'317233.bcm11'/case)]:
            out = base/f'{name}-{split}'
            column = {'reload': 2, 'incoming': 7, 'original': 12}[name]
            if row[column] != '0':
                assert 'invalid or bound point site' in (base/f'{name}-{split}.log').read_text()
                continue
            same_rng = stream(out, 10) == stream(full, 10)
            same_counts = table(out/'copy_numbers_time.dat') == [counts[0], *counts[split+1:]]
            same_labels = table(out/'observables_time.dat') == [labels[0], *labels[-(11-split):]]
            last = (out/'restart.rsdat').read_bytes()
            assert [same_labels, same_counts, same_rng, last == state] == [
                x == 'same' for x in row[column+1:column+5]]
            if name == 'incoming':
                flags, d = difference(state, last, kind)
                changes[flags] += 1
                delta = max(delta, d)
            if name != 'original':
                assert stream(source, split) == stream(full, split)
                for step in range(split+1, 11):
                    assert stream(out, step) == stream(full, step)
        peer, own = [base/f'{tag}-{split}' for tag in ('peer', 'self')]
        for out, source in [(peer, base/'export'), (own, ref/case)]:
            for dest, src in [('restart.dat', f'restart{split}.dat'), ('rng_state', f'rng_state{split}')]:
                assert (out/dest).read_bytes() == (source/'RESTARTS'/src).read_bytes()
            assert stream(out, 10) == stream(full, 10)
            assert table(out/'DATA/copy_numbers_time.dat') == [counts[0], *counts[split+1:], counts[-1]]
            expected = labels[-(10-split):]
            assert table(out/'DATA/observables_time.dat') in (expected, expected+[expected[-1]])
        for filename in ('observables_time.dat', 'copy_numbers_time.dat', 'trajectory.xyz', 'final_coords.xyz'):
            assert (peer/'DATA'/filename).read_bytes() == (own/'DATA'/filename).read_bytes()
        if (peer/'DATA/final_coords.xyz').read_bytes() != (full/'final_coords.xyz').read_bytes():
            placement[kind] += 1
    print('incoming native differences', dict(changes), 'maximum coordinate delta', delta)
    print('C++ self-restart final XYZ differences from uninterrupted history', dict(placement))


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    result = check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]), *result)
