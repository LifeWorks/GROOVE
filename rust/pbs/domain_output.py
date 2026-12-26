"""Reconstruct distributed rank files independently, then use the public readers."""
from collections import Counter
import csv
import hashlib
import json
import struct
import os
from pathlib import Path
import shutil
import subprocess
import sys

variants = {
    'none': (),
    'shared': ('total',) * 3,
    'distinct': ('left', 'different', 'right'),
    'mixed': ('like', 'different', 'like'),
    'free': (),
}
sparse = os.getenv('SPARSE', '0') == '1'
save_groups = os.getenv('SNAPSHOTS', '0') == '1'
explicit = {'shared', 'mixed', 'canceled'}
event_log = sparse or save_groups or os.getenv('EVENT_LOG', '0') == '1'
points = os.getenv('POINTS', 'bulk')
axial = points in ('axial', 'axial_bulk')
single = points == 'combined' or axial
assert points in ('bulk', 'rotation', 'flat', 'sphere') or single
if axial:
    # Both axial models require a reversible reaction in the input.
    variants = {'none': (), 'shared': ('different',)}
elif points == 'combined':
    variants = {'none': (), 'shared': ('different',), 'free': ()}
elif event_log and points == 'bulk':
    variants['canceled'] = ()
seeds = (17, 832)
layouts = (
    ('one', '1x1x1', 1, 1, '-', 0, 32, 0),
    ('four', '4x1x1', 4, 1, '-', 0, 32, 0),
    ('disabled', '4x1x1', 4, 1, '-', 0, 32, 0),
    ('balanced', '2x2x1', 4, 1, '-', 0, 32, 4),
    ('first', '4x1x1', 4, 1, '-', 0, 7, 0),
    ('last', '2x1x1', 2, 2, 'first', 7, 32, 3),
)
products = ['A(a!1).A(a!1)', 'R(r!1).A(a!1)', 'R(r!1).R(r!1)']


if save_groups:
    layouts += (
        ('resume', '1x1x2', 2, 2, 'four', 6, 32, 5),
        ('still', '2x2x1', 4, 1, 'four', 6, 6, 0),
    )


def track(i):
    return (.125 if i%2 else -.125, 1.25 if i%4 >= 2 else -1.25)


def prepare_tracks(folder, base):
    for kind in 'AR':
        path = folder/f'{kind}.mol'
        text = path.read_text()
        old = 'D       = [20.0,20.0,20.0]'
        assert text.count(old) == 1
        if points == 'axial_bulk' and kind == 'A':
            spec = 'D = [4,4,4]'
        else:
            d = '20' if points == 'axial' else '0.2'
            spec = f'D = [{d},0,0]\nisPromoter = true'
        path.write_text(text.replace(old, spec))
    poses = (base/'distributed_many.txt').read_text().splitlines()
    assert len(poses) == 8
    with (folder/'tracks.txt').open('w') as out:
        for i, row in enumerate(poses):
            y, z = track(i)
            out.write(f'{row[:30]}{(-1 if i<4 else 1):8.3f}{y:8.3f}{z:8.3f}\n')
    text = (base/'distributed_combined.inp').read_text().split('\n', 1)[1]
    rate = '988.19' if points == 'axial' else '300'
    return text.replace('onRate3Dka = 400', f'onRate3Dka = {rate}').replace('offRatekb = 2e6', 'offRatekb = 5e6')


def prepare(root, base):
    folder = root/'input'
    folder.mkdir()
    for name in ('A.mol', 'R.mol'):
        shutil.copy(base/name, folder)
    if points in ('rotation','sphere'):
        from domain_rotation import configure_points
        configure_points(folder, 'both')
    if axial:
        text = prepare_tracks(folder, base)
    elif points in ('flat', 'combined'):
        from domain_planes import configure_points
        configure_points(folder, points)
        text = (base/f'distributed_{points}.inp').read_text()
    else:
        text = (base/'distributed_many.inp').read_text()
    if points == 'sphere':
        text = text.replace('WaterBox = [40,40,40]', 'isSphere = true\n    sphereR = 20')
        assert 'sphereR = 20' in text
    text = text.replace('timeWrite = 1', 'timeWrite = 3\n    pdbWrite = 5')
    if event_log:
        text = text.replace('timeWrite = 3', 'timeWrite = 3\n    assocDissocWrite = true')
    if 'canceled' in variants:
        coords = (base/'distributed_many.txt').read_text()
        shifted = coords.replace('   1.900   3.500   0.000', '  -8.000  15.000   9.000')
        assert shifted != coords
        (folder/'canceled.txt').write_text(shifted)
    head, body = text.split('start reactions\n')
    rules = body.split('end reactions')[0].strip('\n').split('\n\n')
    assert len(rules) == (1 if single else 3)
    for name, labels in variants.items():
        entries = [rule+'\n    observeLabel = '+label for rule, label in zip(rules, labels)]
        lines = [] if name == 'free' else entries or rules
        header = head
        if save_groups:
            options = '    bondedComplexWrite = 6\n    RNGwrite = true\n'
            if name in explicit:
                options += '    checkPoint = 6\n'
            header = header.replace('end parameters', options+'end parameters')
        contents = header+'start reactions\n'+'\n\n'.join(lines)+'\nend reactions\n'
        (folder/f'dense-{name}.inp').write_text(contents)
        if sparse:
            (folder/f'sparse-{name}.inp').write_text(contents.replace('trajWrite = 1', 'trajWrite = 7'))
    (folder/'layouts').write_text(''.join(' '.join(map(str, row))+'\n' for row in layouts))
    for name, items in [('variants', variants), ('seeds', seeds)]:
        (folder/name).write_text(''.join(f'{item}\n' for item in items))


def sha(data):
    return hashlib.sha256(data).hexdigest()


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def owned(folder, ranks, first, last):
    frames = {t: [{} for _ in range(ranks)] for t in range(first, last+1)}
    for rank in range(ranks):
        events = table(folder/f'events-{rank}.tsv')
        assert [int(r['step']) for r in events] == list(frames)
        for row in table(folder/f'particles-{rank}.tsv'):
            poses = frames[int(row['step'])][rank]
            i = int(row['id'])
            assert i not in poses and int(row['kind']) == i//4
            if points == 'flat' or (points == 'combined' and i >= 4):
                assert float(row['z']) == -20.
            if points == 'sphere':
                assert sum(float(row[k])**2 for k in 'xyz') <= 400+1e-11
            if axial and (points == 'axial' or i >= 4):
                assert (float(row['y']), float(row['z'])) == track(i)
                if points == 'axial' and row['partner'] != '-':
                    assert int(row['partner']) == (i+4)%8
            poses[i] = row
        for e in events:
            poses = frames[int(e['step'])][rank]
            assert len(poses) == int(e['particles'])
            bound = 0
            for i, p in poses.items():
                if p['partner'] != '-':
                    j = int(p['partner'])
                    assert i != j and poses[j]['partner'] == str(i)
                    bound += 1
            assert bound == 2*int(e['dimers'])
    for ranks_at_step in frames.values():
        assert sorted(i for r in ranks_at_step for i in r) == list(range(8))
    return frames


def expected(poses, variant):
    counts = [0, 0] if variant == 'free' else [0]*5
    hist = Counter()
    for i, p in poses.items():
        kind = 'AR'[i//4]
        if p['partner'] == '-':
            counts[i//4] += 1
            hist[kind] += 1
        elif i < int(p['partner']):
            j = int(p['partner'])
            counts[2+i//4+j//4] += 1
            hist[kind+'AR'[j//4]] += 1
    if single and variant != 'free':
        assert counts[2] == counts[4] == 0
        counts = [*counts[:2], counts[3]]
    labels = Counter()
    for label, count in zip(variants[variant], counts[2:]):
        labels[label] += count
    return counts, hist, [labels[k] for k in sorted(labels)]


def time_step(text):
    t = float(text)*1e7
    assert abs(t-round(t)) < 1e-8
    return round(t)


def counts(text, header, expected_rows):
    lines = list(csv.reader(text.splitlines()))
    assert lines[0] == ['Time (s)'] + header, lines[0]
    assert [(time_step(t), list(map(int, fields))) for t, *fields in lines[1:]] == expected_rows


def histogram(text, expected_rows):
    frames = []
    for line in text.splitlines():
        if line.startswith('Time (s): '):
            frames.append((time_step(line.split()[-1]), {}))
        else:
            n, composition = line.split('\t')
            key = ''
            for entry in composition.strip().rstrip('.').split('. '):
                name, copies = entry.split(': ')
                key += name*int(copies)
            assert int(n) > 0 and key not in frames[-1][1]
            frames[-1][1][key] = int(n)
    assert frames == expected_rows, (frames, expected_rows)


def cif(text, header, poses, ordered):
    lines = text.splitlines()
    assert lines[0] == 'data_'+header and lines[-1] == '#'
    assert lines[2:5] == [f'_cell.length_{a} 40' for a in 'abc']
    assert '_cell.entry_id '+header in lines
    atoms = [line.split() for line in lines if line.startswith('ATOM ')]
    assert [int(row[1]) for row in atoms] == list(range(1, 2*len(poses)+1))
    result = []
    for atom in atoms:
        result.append(atom[2:])
    pairs = []
    for i, p in sorted(poses.items()):
        kind = 'AR'[i//4]
        xyz = [f'{float(p[k])+20:.3f}' for k in 'xyz']
        for label in ('COM', kind.lower()):
            pairs.append(['CL', label, kind, str(i), '?', *xyz, '0.00', '0.00'])
    assert (result == pairs if ordered else sorted(result) == sorted(pairs))


def check_tables(data, poses, variant, enabled=True):
    samples = [(t, expected(frame, variant)) for t, frame in poses.items()]
    labels = sorted(set(variants[variant]))
    if enabled:
        names = products[1:2] if single else products
        columns = ['A(a)', 'R(r)'] + ([] if variant == 'free' else names)
        counts(data['copy_numbers'], columns, [(t, row[0]) for t, row in samples])
        histogram(data['histogram_complexes'], [(t, row[1]) for t, row in samples])
    if labels:
        counts(data['observables'], labels,
               [(t, row[2]) for t, row in samples if t > 0 or len(labels) == 1])


def check_events(folder, n, frames, variant, seed, label):
    # The owner of the lower ID before the move decides capture or release.
    # Compare all rows against the graph delta, without sampling by timeWrite.
    by_rank = [[] for _ in range(n)]
    totals = [table(folder/f'events-{r}.tsv') for r in range(n)]
    canceled = 0
    all_changes = []
    bonds = breaks = 0
    for step, (t, ranks) in enumerate(frames.items()):
        current = {(i, int(p['partner'])): owner for owner, rank in enumerate(ranks)
                   for i, p in rank.items() if p['partner'] != '-' and i < int(p['partner'])}
        counts = Counter()
        if step:
            for action, delta in [('BOND', current.keys()-previous.keys()),
                                  ('BREAK', previous.keys()-current.keys())]:
                for a, b in sorted(delta):
                    owner = owners[a]
                    if action == 'BOND':
                        bonds += 1
                    else:
                        breaks += 1
                    counts[owner, action] += 1
                    if a < 4 <= b:
                        a, b = b, a
                    row = f'ITR:{t},{action},{"AR"[a//4]},{a},0,{"AR"[b//4]},{b},0'
                    by_rank[owner].append(row)
                    all_changes.append(row)
            # The R-R release probability rounds to 1 at this rate and dt.
            # A retained R-R edge implies a canceled release. No same-step
            # recapture is possible for an initially bound point.
            canceled += sum(a >= 4 for a, b in current.keys() & previous.keys())
            if variant == 'canceled' and seed == 17 and t == 2:
                assert (6, 7) in current.keys() & previous.keys()
        for r in range(n):
            assert int(totals[r][step]['associations']) == counts[r, 'BOND']
            assert int(totals[r][step]['releases']) == counts[r, 'BREAK']
        owners = {i: r for r, rank in enumerate(ranks) for i in rank}
        previous = current
    digest = ''
    for r, expected_rows in enumerate(by_rank):
        path = folder/f'DATA/assoc_dissoc_time_{r}.dat'
        assert path.read_text().splitlines() == expected_rows, (folder, r, expected_rows)
        digest += sha(path.read_bytes())+' '+path.name+'\n'
    merged = ''.join(row+'\n' for row in all_changes)
    (folder/'changes.dat').write_text(merged)
    return all_changes, '\t'.join(map(str, [variant, seed, label, n, bonds, breaks, canceled,
                                          by_rank.count([]), sha(merged.encode()), sha(digest.encode())]))


def groups(poses):
    result = []
    for i in sorted(poses):
        row = poses[i]
        partner = row['partner']
        if partner == '-' or i > int(partner):
            continue
        ids = [i, int(partner)]
        names = ['AR'[x//4] for x in ids]
        coords = [[float(poses[x][key])+20 for key in 'xyz'] for x in ids]
        types, bonds = {}, []
        k = names.count('R')
        name = products[k]
        types[name] = dict(n1=[0, 0, 1], n2=[0, 0, 1], omega=None, phi1=None, phi2=None,
                           sigma=(1, 2, 3.5)[k], theta1=None, theta2=None)
        a, b = (1, 0) if k == 1 else (0, 1)
        bonds.append(dict(molindex1=a, molindex2=b, site1=names[a].lower(),
                          site2=names[b].lower(), type=name))
        result.append(dict(bond_types=types, bonds=bonds, coords=coords, names=names,
                           rotations=[[1, 0, 0, 0]]*len(ids)))
    return result


def archive_steps(parameters, start, end, variant):
    # The original parser aligns restartWrite when it reads the molecules
    # block (#522). Derive the expectation independently of observed files.
    period, requested = (int(parameters[key]) for key in ('timeWrite', 'restartWrite'))
    assert (period, requested) == (3, 8)
    intervals = {max(1, requested // period) * period}
    if save_groups:
        assert parameters['RNGwrite'] == 'true'
        stream = int(parameters.get('checkPoint', period))
        assert stream == (6 if variant in explicit else 3)
        intervals.add(stream)
    return sorted({end} | {t for t in range(start + 1, end + 1)
                           if any(t % interval == 0 for interval in intervals)})


def snapshots(folder, n, frames, variant, seed, label, archives):
    start, end = min(frames), max(frames)
    interval = 6 if variant in explicit else 3
    files = []
    for t in archives:
        base = folder/f'restart-{t}'
        manifest = base/'manifest'
        text = manifest.read_text().splitlines()
        assert len(text) == n+1
        assert text[0].split()[0] == 'NRDM1' and list(map(int, text[0].split()[2:])) == [t, seed, n]
        shards = [base/f'rank-{r}.bin' for r in range(n)]
        assert set(base.iterdir()) == {manifest, *shards}
        for i, path in enumerate(shards):
            data = path.read_bytes()
            assert data[:5] == b'NRDS\x01'
            assert struct.unpack_from('<5Q', data, 5) == (int(text[0].split()[1]), t, seed, n, i)
        files += [manifest]+shards
    steps = sorted({t for t in frames if t > start and t % 6 == 0} | {end})
    images = {folder/f'COMPLEXES/{r}_{t}.json' for t in steps for r in range(n)}
    assert set((folder/'COMPLEXES').glob('*')) == images
    empty = count = bonds = 0
    for t in steps:
        for r in range(n):
            src = folder/f'COMPLEXES/{r}_{t}.json'
            data = json.loads(src.read_text())
            assert data == groups(frames[t][r]), src
            empty += int(not data)
            count += len(data)
            bonds += sum(len(g['bonds']) for g in data)
            if label == 'disabled':
                assert src.read_bytes() == (folder.parent/'four/COMPLEXES'/src.name).read_bytes()
    expected_bonds = sum(p['partner'] != '-' for t in steps for rank in frames[t] for p in rank.values()) // 2
    assert count == bonds == expected_bonds
    digest = ''.join(sha(f.read_bytes())+' '+str(f.relative_to(folder))+'\n' for f in sorted(files+list(images)))
    return '\t'.join(map(str, [variant, seed, label, n, interval, len(archives), len(images), empty,
                              count, bonds, sha(digest.encode())]))


def check(root, reader):
    def read(*args):
        return subprocess.check_output([reader, *map(str, args)], text=True)
    def merge(name):
        return 'histogram' if name == 'histogram_complexes' else 'counts'

    out = ['variant\tseed\tcase\tranks\tstart\tend\ttables\tcifs\tempty_cifs\tchecksums\tframes_sha256\tfiles_sha256']
    logs = ['variant\tseed\tcase\tranks\tbonds\tbreaks\tcanceled\tempty\tsha256\tfiles_sha256']
    compared = ['variant\tseed\tcase\tranks\tsteps\tsampled\tchanges\tunobserved_changes\tevents_sha256\tframes_sha256']
    groups_table = ['variant\tseed\tcase\tranks\tperiod\tarchives\tjson\tempty\tgroups\tbonds\tfiles_sha256']
    joins = ['variant\tseed\ttable\tobservations\tsha256']
    for variant in variants:
        content = (root/'input'/f'dense-{variant}.inp').read_text()
        parameters = dict(tuple(part.strip() for part in line.split('=', 1))
                          for line in content.split('end parameters')[0].splitlines() if '=' in line)
        for seed in seeds:
            parent = root/variant/str(seed)
            for label, _, n, _, _, first, last, _ in layouts:
                folder = parent/label
                enabled = label != 'disabled'
                names = ['copy_numbers', 'histogram_complexes'] if enabled else []
                if variants[variant]:
                    names.append('observables')
                frames = owned(folder, n, first, last)
                global_frames = {t: {i: p for rank in ranks for i, p in rank.items()}
                                 for t, ranks in frames.items()}
                if label == 'one':
                    reference = global_frames
                else:
                    assert global_frames == {t: reference[t] for t in frames}
                samples = [t for t in frames if t % 3 == 0 or t in (first, last)]
                images = [t for t in frames if t % 5 == 0 or t in (first, last)] if enabled else []
                if label == 'first':
                    first_samples = samples
                paths = {name: [folder/f'DATA/{name}_time_{r}.dat' for r in range(n)] for name in names}
                tables = {path for group in paths.values() for path in group}
                cifs = {folder/f'PDB/{r}_{t}.cif' for r in range(n) for t in images}
                changes = {folder/f'DATA/assoc_dissoc_time_{r}.dat' for r in range(n)} if event_log else set()
                assert tables | changes == set((folder/'DATA').glob('*'))
                if event_log:
                    events, result = check_events(folder, n, frames, variant, seed, label)
                    logs.append(result)
                    merged_changes = read('changes', '--ranks', n, folder)
                    assert (folder/'changes.dat').read_text() == merged_changes
                    if sparse:
                        alternate = root/'sparse'/variant/str(seed)/label
                        selected = {t for t in frames if t % 7 == 0 or t in (first, last)}
                        assert read('changes', '--ranks', n, alternate) == merged_changes
                        for r in range(n):
                            for filename in (f'events-{r}.tsv', f'DATA/assoc_dissoc_time_{r}.dat'):
                                assert (folder/filename).read_bytes() == (alternate/filename).read_bytes()
                        sampled = read('domains', '--ranks', n, alternate)
                        expected_rows = [p for t in sorted(selected) for _, p in sorted(global_frames[t].items())]
                        assert list(csv.DictReader(sampled.splitlines(), delimiter='\t')) == expected_rows
                        (alternate/'merged.tsv').write_text(sampled)
                        (alternate/'changes.dat').write_text(merged_changes)
                        between = sum(int(row.split(',')[0].split(':')[1]) not in selected for row in events)
                        compared.append('\t'.join(map(str, [variant, seed, label, n, len(frames),
                                                           len(selected), len(events), between,
                                                           sha(merged_changes.encode()), sha(sampled.encode())])))
                    if label == 'one':
                        reference_events = events
                    elif label == 'first':
                        first_events = events
                    elif label == 'last':
                        assert first_events+events == reference_events
                    elif label in ('resume', 'still'):
                        assert events == [row for row in reference_events
                                          if first < int(row.split(',')[0].split(':')[1]) <= last]
                    else:
                        assert reference_events == events
                    if label == 'disabled':
                        for path in changes:
                            assert path.read_bytes() == (parent/'four/DATA'/path.name).read_bytes()
                assert cifs == set((folder/'PDB').glob('*'))
                archives = archive_steps(parameters, first, last, variant)
                assert set(folder.glob('restart-*')) == {folder/f'restart-{t}' for t in archives}
                if save_groups:
                    groups_table.append(snapshots(folder, n, frames, variant, seed, label, archives))
                empty = 0
                for r in range(n):
                    check_tables({name: group[r].read_text() for name, group in paths.items()},
                                 {t: frames[t][r] for t in samples}, variant, enabled)
                    for t in images:
                        cif((folder/f'PDB/{r}_{t}.cif').read_text(), f'{r}_{t}', frames[t][r], True)
                        empty += int(not frames[t][r])
                if label == 'four':
                    assert empty >= 2
                combined = read('domains', '--ranks', n, folder)
                rows = list(csv.DictReader(combined.splitlines(), delimiter='\t'))
                assert rows == [p for frame in global_frames.values() for i, p in sorted(frame.items())]
                (folder/'merged.tsv').write_text(combined)
                merged = {name: read(merge(name), *group) for name, group in paths.items()}
                check_tables(merged, {t: global_frames[t] for t in samples}, variant, enabled)
                for name, data in merged.items():
                    (folder/f'{name}.dat').write_text(data)
                    if label in ('four', 'balanced', 'disabled'):
                        assert data == (parent/f'one/{name}.dat').read_text()
                if enabled:
                    centers = read('centers', '--ranks', n, folder/'PDB')
                    dest = folder/'combined'
                    dest.mkdir()
                    for t in images:
                        data = read('merge-cif', '--ranks', n, '--step', t, folder/'PDB')
                        cif(data, f'0_{t}', global_frames[t], False)
                        (dest/f'0_{t}.cif').write_text(data)
                    assert read('centers', '--ranks', 1, dest) == centers
                    expected_centers = [[str(t), str(i), 'AR'[i//4],
                                         *(f'{float(p[k])+20:.3f}' for k in 'xyz')]
                                        for t in images for i, p in sorted(global_frames[t].items())]
                    rows = list(csv.reader(centers.splitlines()))
                    assert rows[0] == ['iteration', 'id', 'type', 'x', 'y', 'z']
                    assert [[*row[:3], *(f'{float(x):.3f}' for x in row[3:])] for row in rows[1:]] == expected_centers
                else:
                    assert not (folder/'PDB').exists()
                    assert (folder/'DATA').exists() == bool(names or event_log)
                checksums = 0
                if label == 'disabled':
                    files = list(folder.glob('events-*'))+list(folder.glob('particles-*'))
                    files += list(folder.glob('restart-*/*'))+list(tables)
                    assert len(files) == 2*n+len(archives)*(n+1)+len(tables)
                    for path in files:
                        assert path.read_bytes() == (parent/'four'/path.relative_to(folder)).read_bytes()
                        checksums += 1
                if label == 'last':
                    assert first_samples[-1] == samples[0] == 7
                    steps = first_samples+samples[1:]
                    joined = {}
                    for name in names:
                        result = read('join', merge(name), parent/f'first/{name}.dat', folder/f'{name}.dat')
                        joined[name] = result
                        total = len(steps)-int(name == 'observables' and len(set(variants[variant])) > 1)
                        joins.append(f'{variant}\t{seed}\t{name}\t{total}\t{sha(result.encode())}')
                    check_tables(joined, {t: reference[t] for t in steps}, variant)
                digest = ''.join(sha(f.read_bytes())+' '+str(f.relative_to(folder))+'\n' for f in sorted(tables|cifs))
                out.append('\t'.join(map(str, [variant, seed, label, n, first, last, len(tables), len(cifs),
                                               empty, checksums, sha(combined.encode()), sha(digest.encode())])))
                print(variant, seed, label, 'ok', flush=True)
    if event_log:
        (root/'events.tsv').write_text('\n'.join(logs)+'\n')
    if save_groups:
        (root/'snapshots.tsv').write_text('\n'.join(groups_table)+'\n')
    if sparse:
        (root/'sparse.tsv').write_text('\n'.join(compared)+'\n')
    (root/'output.tsv').write_text('\n'.join(out)+'\n')
    (root/'joined.tsv').write_text('\n'.join(joins)+'\n')


if __name__ == '__main__':
    {'prepare': prepare, 'check': check}[sys.argv[1]](*map(Path, sys.argv[2:]))
