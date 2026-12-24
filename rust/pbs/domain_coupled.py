"""Replay state decisions using public trajectories and independent keyed draws."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from domain_states import clock, layouts, seeds, sha, stream, tables

# The pair rates sum to 1e10 so a release attempt is certain. The
# probability of changing state at release is independent of its draw.
cases = {
    # free L and H rates, L and H chances on release, H radius, initial A states
    'cycle': ((0, 0), (1, 1), 1, [0]),
    'chance': ((0, 0), (.30, .65), 1, [0]),
    'inactive': ((0, 0), (0, 0), 1, [0]),
    'free': ((1e10, 1e10), (0, 0), 1, [0]),
    'blocked': ((0, 0), (1, 1), 2, [0]),
    'conflict': ((1e10, 0), (0, 0), 8, [0]),
    'mixed': ((3e6, 1e6), (.30, .65), 1.5, [0, 0, 1, 1]),
    'shared': ((3e6, 1e6), (.30, .65), 1.5, [0, 0, 1, 1]),
}


def prepare(root, base):
    folder = root/'input'
    folder.mkdir()
    for name in 'AB':
        shutil.copy(base/f'{name}.mol', folder)
    for variant, (rates, chances, radius, initial) in cases.items():
        n = len(initial)
        if n == 4:
            poses = [(-.5, -6, 0), (-.5, -2, 0), (-.75, 2, 0), (-.75, 6, 0),
                     (.5, -6, 0), (.5, -2, 0), (.75, 2, 0), (.75, 6, 0)]
        else:
            poses = [(-.5, 0, 0), (.5, 0, 0)] if variant != 'free' else [(-12, -12, -12), (12, 12, 12)]
        coords = ''.join(f'ATOM  {i+1:5} COM    {kind} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
                         for i, (kind, (x, y, z)) in enumerate(zip('A'*n+'B'*n, poses)))
        (folder/f'{variant}.txt').write_text(coords)
        groups = ','.join(f'{initial.count(i)}(x~{key})' for i, key in enumerate('LH') if i in initial)
        text = f'''start parameters
    nItr=25
    timeStep=0.1
    timeWrite=1
    trajWrite=1
    restartWrite=8
    assocDissocWrite=true
    bondedComplexWrite=4
end parameters
start boundaries
    WaterBox=[40,40,40]
end boundaries
start molecules
    A:{groups}
    B:{n}
end molecules
start reactions
'''
        for i, key in enumerate('LH'):
            a, b = f'A(x~{key})', 'B(x)'
            lhs, rhs = (b, a) if i == 0 else (a, b)
            product = lhs[:-1]+'!1).'+rhs[:-1]+'!1)'
            next_state = 'LH'[1-i]
            label = 'combined' if variant == 'shared' else 'pairs'
            change = 'combined' if variant == 'shared' else 'edits'
            text += f'''    {lhs} + {rhs} <-> {product}
    onRate3Dka=1e8
    offRatekb={(1-chances[i])*1e10:.0f}
    kcat={chances[i]*1e10:.0f}
    sigma={radius if i else 1}
    coupledRxnLabel=change{key}
    observeLabel={label}

    {a} -> A(x~{next_state})
    rate={rates[i]:.0f}
    rxnLabel=change{key}
    observeLabel={change}

'''
        (folder/f'{variant}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str, row))+'\n' for row in layouts))
    for name, values in [('variants', cases), ('seeds', seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))


def release_draw(seed, t, lower, upper):
    mask = (1 << 64)-1

    def key(x):
        x = (x+0x9e3779b97f4a7c15) & mask
        x = ((x ^ (x >> 30))*0xbf58476d1ce4e5b9) & mask
        x = ((x ^ (x >> 27))*0x94d049bb133111eb) & mask
        return x ^ (x >> 31)
    x = seed
    for field in (t, lower, upper, 4):
        x = key(x) ^ field
    return (key(x) >> 11) / 2**53


def decode(base, step, n, records, expected, rate_prefix=None, partners=(1,)):
    folder = base/f'restart-{step}'
    head = (folder/'manifest').read_text().splitlines()[0].split()
    version = 5 if rate_prefix else 2
    assert head[0] == f'NRDM{version}'
    if rate_prefix:
        assert tuple(map(int, head[1:])) == (rate_prefix[0], step, rate_prefix[1], n, rate_prefix[2])
    seen = set()
    total = history = 0
    for rank in range(n):
        raw = (folder/f'rank-{rank}.bin').read_bytes()
        assert raw[:5] == b'NRDS'+bytes([version])
        offset = 5

        def get(fmt):
            nonlocal offset
            values = struct.unpack_from('<'+fmt, raw, offset)
            offset += struct.calcsize('<'+fmt)
            return values
        ident, t, seed, count, own = get('5Q')
        if rate_prefix:
            assert (ident, seed, *get('Q')) == rate_prefix
        labels, edits = get('QQ')
        assert (t, count, own, labels) == (step, n, rank, 1)
        total += edits
        while offset < len(raw):
            tag, size = get('QQ')
            assert tag == 0 and size in (1, 2)
            ids = []
            for _ in range(size):
                i, k, x, y, z, state = get('QQdddQ')
                assert i not in seen
                seen.add(i)
                ids.append(i)
                assert (k, state, (x, y, z)) == records[i][:3]
            if size == 2:
                assert records[ids[0]][3] == ids[1] and records[ids[1]][3] == ids[0]
            else:
                assert records[ids[0]][3] is None
            for _ in range(get('Q')[0]):
                peer, d, w, state = get('QddQ')
                assert size == 1 and records[peer][0] in partners and state == 0
                assert 0 < d and 0 < w and math.isfinite(w)
                history += 1
        assert offset == len(raw)
    assert total == expected and seen == set(records)
    return history


def frames(folder, reader, n, first, last, *, cache=True):
    if reader is None:
        raw = (folder/'merged.tsv').read_bytes()
    else:
        raw = subprocess.check_output([reader, 'domains', '--ranks', str(n), folder])
        if cache:
            (folder/'merged.tsv').write_bytes(raw)
    result = {t: {} for t in range(first, last+1)}
    for r in csv.DictReader(raw.decode().splitlines(), delimiter='\t'):
        i, t = int(r['id']), int(r['step'])
        assert i not in result[t]
        result[t][i] = (int(r['kind']), int(r.get('state',0)), tuple(float(r[k]) for k in 'xyz'),
                        None if r['partner'] == '-' else int(r['partner']))
    return result, sha(raw)


def check_capture(before, after, i, j, sigma):
    """Both endpoints were free. Check their move into the new contact."""
    assert before[j][3] is None
    a, b = before[i][2], before[j][2]
    distance = math.dist(a, b)
    assert distance >= sigma * (1-1e-10)
    planar = os.environ.get("PLANAR_TYPES", "")
    for axis, (x, y) in enumerate(zip(a, b)):
        # These fixtures use equal mobility except on a fixed normal.
        da, db = (int(axis != 2 or k not in planar) for k in "AB")
        delta = (y-x)*(1-sigma/distance)/max(da+db, 1)
        assert abs(after[i][2][axis]-(x+da*delta)) < 1e-8
        assert abs(after[j][2][axis]-(y-db*delta)) < 1e-8


def inspect(folder, reader, variant, seed, layout, control, *, edit=None, parent=None, prefix=None,
            other_chance=None):
    label, grid, n, threads, source, first, last, balance = layout
    rates, chances, radius, initial = cases[variant]
    if edit:
        rates, chances = edit
    m = len(initial)
    partners = (1, 2) if other_chance is not None else (1,)
    def partner_kind(peer):
        assert m <= peer < 2*m
        return 2 if other_chance is not None and peer >= m + m//2 else 1
    data, digest = frames(folder, reader, n, first, last)
    if parent:
        assert data[first] == parent[0][first]
    elif control:
        assert data == {t: control[0][t] for t in data}, folder
    else:
        assert [data[0][i][1] for i in range(m)] == initial
    shared = variant == 'shared'
    totals = Counter()
    edited = (parent or control)[1][first] if (parent or control) else 0
    series = {}
    observations = [['Time (s)', 'combined'] if shared else ['Time (s)', 'edits', 'pairs']]
    expected = []

    def counts(stem):
        if reader is None:
            name = "counts" if stem == "copy_numbers" else "observables"
            return (folder/(name+".dat")).read_bytes()
        return subprocess.check_output([reader, 'counts',
                                        *(folder/f'DATA/{stem}_time_{r}.dat' for r in range(n))])
    numbers = counts('copy_numbers')
    rows = tables(numbers.decode())
    header = ['Time (s)', 'A(x~L)', 'A(x~H)', 'B(x)']
    if other_chance is not None:
        header.append('D(x)')
    header.extend(['B(x!1).A(x~L!1)', 'A(x~H!1).B(x!1)'])
    if other_chance is not None:
        header.extend(['A(x~L!1).D(x!1)', 'D(x!1).A(x~H!1)'])
    assert rows[0] == header
    assert len(rows) == len(data)+1
    for t, current in data.items():
        assert sorted(current) == list(range(m*2))
        free, bound = [0, 0], [0, 0]*len(partners)
        unbound = Counter()
        for i, (kind, state, xyz, partner) in current.items():
            assert kind == (partner_kind(i) if i >= m else 0)
            if kind in partners:
                assert state == 0 and (partner is None or partner < m)
                unbound[kind] += int(partner is None)
                continue
            assert state in (0, 1)
            if partner is None:
                free[state] += 1
            else:
                assert m <= partner < 2*m
                bound[2*(partner_kind(partner)-1)+state] += 1
                assert current[partner][3] == i
                assert abs(math.dist(xyz, current[partner][2])-(radius if state else 1)) < 1e-8
            for j in range(m, m*2):
                if partner is None and current[j][3] is None:
                    assert math.dist(xyz, current[j][2]) >= (radius if state else 1)*(1-1e-10)
            if variant in ('cycle', 'chance', 'inactive'):
                assert (partner is not None) == bool(t % 2)
            if variant == 'blocked':
                assert state == 0 and (partner is not None) == bool(t)
            if variant == 'free':
                assert state == t % 2 and partner is None
            if t == first:
                continue
            _, old, pos, peer = data[t-1][i]
            if peer is not None:
                draw = release_draw(seed, t, i, peer)
                other = partner_kind(peer) == 2
                chosen = draw < (other_chance if other else chances)[old]
                assert partner in (None, peer) and xyz == pos
                if partner is None:
                    totals['breaks'] += 1
                    totals['coupled'] += int(chosen)
                    if other:
                        totals['other_breaks'] += 1
                        totals['other_coupled'] += int(chosen)
                    assert state == old ^ int(chosen)
                else:
                    totals['restored'] += 1
                    assert state == old
            else:
                draw = next(stream(seed, t, i, 3))
                chosen = draw < -math.expm1(-rates[old]*1e-7)
                if chosen:
                    if partner is None:
                        assert xyz == pos
                    else:
                        assert state != old
                        check_capture(data[t-1], current, i, partner, radius if state else 1)
                        totals['activated_bound'] += 1
                    totals['free' if state != old else 'reverted'] += 1
                else:
                    assert state == old
                totals['bonds'] += int(partner is not None)
            edited += int(old != state)
        if t > first:
            for action in ('BOND', 'BREAK'):
                for i in range(m):
                    _, old, _, prior = data[t-1][i]
                    after = current[i][3]
                    if prior == after or (action == 'BOND') != (prior is None):
                        continue
                    j = prior if prior is not None else after
                    active = current[i][1] if action == 'BOND' else old
                    if partner_kind(j) == 2:
                        ends = f'D,{j},0,A,{i},0' if active else f'A,{i},0,D,{j},0'
                    else:
                        ends = f'A,{i},0,B,{j},0' if active else f'B,{j},0,A,{i},0'
                    expected.append(f'ITR:{t},{action},{ends}')
        stamp, *cols = rows[t-first+1]
        assert sum(free) == sum(unbound.values())
        assert clock(stamp) == t and list(map(int, cols)) == [*free, *(unbound[k] for k in partners), *bound]
        if shared:
            observations.append([stamp, str(edited+sum(bound))])
        elif t:
            observations.append([stamp, str(edited), str(sum(bound))])
        series[t] = edited
        if t == last or (t > first and (t % 8 == 0 or prefix)):
            totals['history'] += decode(folder, t, n, current, edited, prefix(t) if prefix else None, partners)
    if control:
        assert series == {t: control[1][t] for t in series}
    assert edited-series[first] == totals['free']+totals['coupled']
    obs = counts('observables')
    assert tables(obs.decode()) == observations
    events = ((folder/"changes.dat").read_bytes() if reader is None else
              subprocess.check_output([reader, 'changes', '--ranks', str(n), folder]))
    assert events.decode().splitlines() == expected
    assert len(expected) == totals['bonds']+totals['breaks']
    if reader is not None:
        if totals['activated_bound']:
            print("activated_bound", variant, seed, label, totals['activated_bound'])
        for dest, content in [('changes.dat', events), ('counts.dat', numbers), ('observables.dat', obs)]:
            (folder/dest).write_bytes(content)
    if label == 'one' and variant == 'conflict':
        assert totals['reverted'] > 0
    extra = [totals['other_breaks'], totals['other_coupled']] if other_chance is not None else []
    return [variant, seed, label, n, first, last,
            *(totals[k] for k in ['free', 'coupled', 'reverted', 'restored', 'bonds', 'breaks', 'history']),
            *extra, digest, sha(events), sha(numbers), sha(obs)], (data, series)


def check(root, reader):
    out = ['variant\tseed\tcase\tranks\tfirst\tlast\tfree\tcoupled\treverted\trestored\tbonds\tbreaks\thistory\tframes_sha256\tchanges_sha256\tcounts_sha256\tobservations_sha256']
    mixed = {}
    for variant in cases:
        for seed in seeds:
            control = None
            for layout in layouts:
                label = layout[0]
                folder = root/variant/str(seed)/label
                row, current = inspect(folder, reader, variant, seed, layout, control)
                if control is None:
                    control = current
                if variant == 'mixed':
                    mixed[seed, label] = row[1:-1]
                if variant == 'shared':
                    assert mixed[seed, label] == row[1:-1]
                out.append('\t'.join(map(str,row)))
            print(variant, seed, 'ok', flush=True)
    (root/'coupled.tsv').write_text('\n'.join(out)+'\n')


if __name__ == '__main__':
    {'prepare': prepare, 'check': check}[sys.argv[1]](*map(Path, sys.argv[2:]))
