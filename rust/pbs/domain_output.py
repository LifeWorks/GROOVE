"""Reconstruct distributed rank files independently, then use the public readers."""
from collections import Counter
import csv
import hashlib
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


def prepare(root, base):
    folder = root/'input'
    folder.mkdir()
    for name in ('A.mol', 'R.mol'):
        shutil.copy(base/name, folder)
    text = (base/'distributed_many.inp').read_text()
    text = text.replace('timeWrite = 1', 'timeWrite = 3\n    pdbWrite = 5')
    head, body = text.split('start reactions\n')
    rules = body.split('end reactions')[0].strip('\n').split('\n\n')
    assert len(rules) == 3
    for name, labels in variants.items():
        entries = [rule+'\n    observeLabel = '+label for rule, label in zip(rules, labels)]
        lines = [] if name == 'free' else entries or rules
        (folder/f'{name}.inp').write_text(head+'start reactions\n'+'\n\n'.join(lines)+'\nend reactions\n')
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
        columns = ['A(a)', 'R(r)'] + ([] if variant == 'free' else products)
        counts(data['copy_numbers'], columns, [(t, row[0]) for t, row in samples])
        histogram(data['histogram_complexes'], [(t, row[1]) for t, row in samples])
    if labels:
        counts(data['observables'], labels,
               [(t, row[2]) for t, row in samples if t > 0 or len(labels) == 1])


def check(root, reader):
    def read(*args):
        return subprocess.check_output([reader, *map(str, args)], text=True)
    def merge(name):
        return 'histogram' if name == 'histogram_complexes' else 'counts'

    out = ['variant\tseed\tcase\tranks\tstart\tend\ttables\tcifs\tempty_cifs\tchecksums\tframes_sha256\tfiles_sha256']
    joins = ['variant\tseed\ttable\tobservations\tsha256']
    for variant in variants:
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
                assert tables == set((folder/'DATA').glob('*'))
                assert cifs == set((folder/'PDB').glob('*'))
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
                    assert (folder/'DATA').exists() == bool(names)
                checksums = 0
                if label == 'disabled':
                    files = list(folder.glob('events-*'))+list(folder.glob('particles-*'))
                    files += list(folder.glob('restart-*/*'))+list(tables)
                    assert len(files) == 2*n+4*(n+1)+len(tables)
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
    (root/'output.tsv').write_text('\n'.join(out)+'\n')
    (root/'joined.tsv').write_text('\n'.join(joins)+'\n')


if __name__ == '__main__':
    {'prepare': prepare, 'check': check}[sys.argv[1]](*map(Path, sys.argv[2:]))
