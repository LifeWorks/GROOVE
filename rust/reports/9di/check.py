"""Check retained frame order, complete particles and normalized documents."""
from collections import Counter
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
solver = '3f3ebadb23b6c202bcae728f9b3390f7b713ddc8'
driver = '56ef0898ec2adc8683b522d543b6ea3bc4af5a1a'


def check():
    summary = here/'xyz.tsv'
    old = b''.join(summary.read_bytes().splitlines(keepends=True)[:359])
    assert hashlib.sha256(old).hexdigest() == '828f30295b4fd4b3ce87bba5231243269f65a39f1985704e73ee760420f812bf'
    with summary.open() as f:
        rows = list(csv.reader(f, delimiter='\t'))[1:]
    seen = {}
    for i, row in enumerate(rows):
        group, case, variant = row[:3]
        key = group, case, variant
        assert key not in seen and row[7:11] == ['0', 'same', 'ok', 'ok']
        assert re.fullmatch('[a-f0-9]{64}', row[-1]) and int(row[3]) > 0
        assert (group == 'mixed') == (i >= 358)
        seen[key] = row
    missing = 0
    for kind in ('source', 'sink', 'both', 'parent', 'birthU', 'birthP', 'lossU', 'lossP'):
        for style in ('events', 'separate', 'shared', 'first'):
            for seed in (1, 3, 123, 207):
                name = f'{kind}-{style}-{seed}'
                def lookup(s):
                    return seen['mixed', name, s]
                for variant in ('rust', 'original', 'adjusted'):
                    assert lookup(variant)[3] == '11'
                assert lookup('rust')[4] == lookup('adjusted')[4]
                if kind not in ('birthP', 'lossU', 'lossP'):
                    assert lookup('original')[3:] == lookup('adjusted')[3:]
                for t in (1, 4, 9):
                    peer, own, inc, reload = [lookup(f'{op}-{t}') for op in ('peer', 'self', 'incoming', 'reload')]
                    assert peer[3:] == own[3:] and int(peer[3]) == 10-t
                    assert int(inc[3]) == 11-t and inc[3:] == reload[3:]
                    original = f'original-{t}'
                    if ('mixed', name, original) in seen:
                        assert int(lookup(original)[3]) == 11-t
                    else:
                        assert kind == 'birthP'
                        missing += 1
    assert missing == 40 and len(rows) == 2622
    assert [sum(int(r[i]) for r in rows) for i in range(3, 7)] == [19126, 580857, 1501, 1215]
    return rows


def verify(root, rows):
    def job(n):
        path = root/f'{n}.bcm11'
        lines = (path/'job.log').read_text().splitlines()
        assert lines[0] == 'Testing '+solver and lines[-1] == 'exit=0'
        return path, lines

    for n, count in [(317253, 601), (317255, 512)]:
        _, log = job(n)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', '\n'.join(log), re.M))) == count
    src, log = job(317256)
    assert log[1] == 'Driver '+driver
    assert log[5:11] == [f'Source {n}.bcm11' for n in (317144, 317103, 317146)] + [
        f'Mixed {n}.bcm11' for n in (317252, 317233, 317234)]
    assert (src/'xyz.tsv').read_bytes() == (here/'xyz.tsv').read_bytes()
    assert (root/'317151.bcm11/xyz.tsv').read_bytes() == b''.join(
        (here/'xyz.tsv').read_bytes().splitlines(keepends=True)[:359])
    reorders = Counter()
    for row in rows:
        group, case, variant = row[:3]
        out = src/'outputs'/'-'.join(row[:3])
        data = (out/'clean.xyz').read_bytes()
        assert hashlib.sha256(data).hexdigest() == row[-1]
        assert len(data.splitlines()) == int(row[3])*2 + int(row[4])
        assert len((out/'rows.csv').read_bytes().splitlines()) == int(row[4])+1
        assert (out/'last.pdb').read_bytes().endswith(b'END\n')
        if group != 'mixed':
            continue
        base = root/'317252.bcm11'/case
        if variant in ('adjusted', 'original'):
            ref = '317234.bcm11' if variant == 'adjusted' else '317233.bcm11'
            folder = root/ref/case/'DATA'
        elif variant == 'rust':
            folder = base/'full'
        elif variant.startswith(('peer-', 'self-')):
            folder = base/variant/'DATA'
        else:
            folder = base/variant
        raw = (folder/'trajectory.xyz').read_bytes().splitlines(keepends=True)
        tags = [j for j, line in enumerate(raw) if line.startswith(b'iteration: ')]
        assert len(tags) == int(row[3]) + int(row[6])
        frames = [(raw[j], raw[j+1:end-1]) for j, end in zip(tags, tags[1:]+[len(raw)+1])]
        if row[6] == '1':
            end = frames.pop()
            if frames[-1] != end:
                title, first = frames[-1]
                assert title == end[0] and int(raw[tags[-2]-1]) > len(first)
                assert len(first) == len(end[1]) and len(first) % 2 == 0
                assert Counter(zip(first[::2], first[1::2])) == Counter(zip(end[1][::2], end[1][1::2]))
                reorders[variant.partition('-')[0]] += 1
        assert int(row[5]) == sum(int(raw[tag-1]) != len(body) for tag, (_, body) in zip(tags, frames))
        assert data == b''.join(f'{len(body)}\n'.encode()+title+b''.join(body) for title, body in frames)
    print('reordered terminal frames', dict(reorders))


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    rows = check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]), rows)
    print('2622 inputs, 19126 frames, 580857 rows, 1501 length corrections, 1215 terminal repeats')
