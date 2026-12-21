"""Reconstruct cumulative changes separately from instantaneous counts."""
from collections import Counter, defaultdict
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
original = '8393559556b77bc787d6748380d44c06960a6fe5'
reference = 'd01a7728d0500a290a5e2dd613370128477dd0ce'
solver = '1af6463b38e5254da6e6d7bf74c05ccf2e9c04ea'
driver = '6ddc417b5db6d607b7b2ff0bee6e4fdd58f29200'
kinds = ('source', 'sink', 'both', 'parent', 'birthU', 'birthP', 'lossU', 'lossP')
styles = ('events', 'separate', 'shared', 'first')
affected = ('birthP', 'lossU', 'lossP')


def data(name):
    with (here / (name + '.tsv')).open() as f:
        return list(csv.reader(f, delimiter='\t'))[1:]


def samples(prefix):
    todo = {(k, style, str(seed)) for k in kinds for style in styles for seed in (1, 3, 123, 207)}
    series = defaultdict(list)
    for case, step, time, counts, observed in data(prefix + 'samples'):
        assert int(step) == len(series[case]) + 1 and float(time) == int(step) / 10000000
        series[case].append((counts, observed))
    for case, kind, style, seed, rc, cols, labels, first, last in data(prefix + 'reference'):
        todo.remove((kind, style, seed))
        assert case == f'{kind}-{style}-{seed}' and rc == '0'
        assert cols == 'A(s),B(s~U),B(s~P)'
        names = 'changes'
        if style == 'separate':
            if kind in ('both', 'sink', 'lossU', 'lossP'):
                names += ',lost'
            if kind in ('both', 'source', 'parent', 'birthU', 'birthP'):
                names += ',made'
        if style in ('shared', 'first'):
            names = 'net'
        assert labels == names
        assert len(series[case]) == 10 and [first, last] == [series[case][i][1] for i in (0, -1)]
        if prefix:
            continue
        prior, made, lost = 0, 5, 5
        for counts, observed in series[case]:
            a, u, p = map(int, counts.split(','))
            assert min(a, u, p) >= 0
            if kind in kinds[:4]:
                assert u + p == 12
                total, initial = a, 5
            else:
                assert a == 5
                total, initial = u + p, 12
            changes = 12 - u if kind in ('lossP', 'birthP') else p
            assert changes >= prior
            prior = changes
            values = list(map(int, observed.split(',')))
            if style == 'separate' and kind == 'both':
                assert values[0] == changes and values[1] + values[2] - initial == total
                assert values[1] <= lost and values[2] >= made
                lost, made = values[1:]
            else:
                expected = {'events': [changes], 'separate': [changes, total],
                            'shared': [changes + total - initial], 'first': [changes + total]}
                assert values == expected[style], (case, counts, observed, expected)
    assert not todo and len(series) == 128
    return series


def independent():
    stock, series = samples('original_'), samples('')
    delta = Counter(case.split('-')[0] for case in series
                    for left, right in zip(stock[case], series[case]) if left != right)
    assert delta == dict(birthP=152, lossU=112, lossP=160), delta
    final = {}
    for row in data('population'):
        case, seed, end, raw = row[:4]
        assert case not in final and case.endswith('-' + seed) and end == '10'
        assert row[4:8] == ['same'] * 4 and set(row[8:12]) <= {'same', 'diff'}
        assert (raw == 'diff') == (case.split('-')[0] in affected) == (stock[case] != series[case])
        assert raw in ('diff', 'same') and (raw == 'same') == (row[8:12] == ['same'] * 4)
        assert set(row[12:14]) <= {'36', '37'} and re.fullmatch('[a-f0-9]{64}', row[-1])
        final[case] = row[-1]
    assert set(final) == set(series)
    return stock, series, final


def check():
    stock, series, final = independent()
    want = {(case, mode, part) for case in series for mode in ('local', 'spatial', 'blocks')
            for part in ('first', 'last')} | {(case, 'full', 'full') for case in series}
    segments = data('parallel')
    sha_by_part = {}
    for case, mode, part, ranks, threads, n, sha in segments:
        want.remove((case, mode, part))
        assert (ranks, threads) == (('2', '2') if part == 'last' else ('4', '1'))
        assert re.fullmatch('[0-9a-f]{64}', sha) and int(n) > 0
        assert sha == sha_by_part.setdefault((case, part), sha)
        if part != 'first':
            assert sha == final[case]
    assert not want
    return stock, series, final, segments


def particles(body):
    # Independent centered points have one center and one site with the
    # same coordinates. Keep each pair intact, including multiplicity.
    assert len(body) % 2 == 0
    pairs = list(zip(body[::2], body[1::2]))
    assert all(center == site for center, site in pairs)
    return Counter(pairs)


def trajectory(folder, tally=None):
    lines = (folder / 'trajectory.xyz').read_bytes().splitlines(keepends=True)
    starts = [i for i, line in enumerate(lines) if line.startswith(b'iteration: ')]
    assert starts[0] == 1
    frames = []
    for index, end in zip(starts, starts[1:] + [len(lines) + 1]):
        size = int(lines[index - 1])
        body = lines[index + 1:end - 1]
        if size != len(body):
            assert tally is not None
            tally['incorrect lengths'] += 1
        frames.append((int(lines[index].split()[1]), body))
    if tally is not None and frames[-2][0] == frames[-1][0]:
        end = frames.pop()
        assert particles(end[1]) == particles(frames[-1][1])
        if frames[-1] != end:
            tally['reordered terminal duplicates'] += 1
        tally['terminal duplicates'] += 1
    return frames


def verify(root, stock, series, final, segments):
    def job(n, rev, *prefix):
        folder = root / f'{n}.bcm11'
        rows = (folder / 'job.log').read_text().splitlines()
        assert rows[:1+len(prefix)] == ['Testing ' + rev, *prefix] and rows[-1] == 'exit=0'
        return folder

    def files(folder):
        return {f.relative_to(folder): f.read_bytes() for f in folder.rglob('*') if f.is_file()}

    def streams(folder):
        result = []
        for i in range(1, 11):
            src = (folder / 'RESTARTS' / f'rng_state{i}').read_bytes()
            assert len(src) == 5000
            result.append(src[:4996])
        return result

    def table(folder, name):
        with (folder / (name + '_time.dat')).open() as f:
            return list(csv.reader(f))

    raw = job(317233, original, 'Source 317146.bcm11')
    adj = job(317234, reference, 'Source 317146.bcm11')
    serial = job(317236, solver, 'Driver ' + driver, 'Source 317233.bcm11', 'Adjusted 317234.bcm11')
    mpi = job(317238, solver, 'Driver ' + driver, 'GUI job 317236.bcm11')
    for n, expected in [(317235, 599), (317237, 510)]:
        log = (job(n, solver) / 'job.log').read_text()
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == expected
    for folder, prefix, names in [(raw, 'original_', ['samples', 'reference']),
                                  (adj, '', ['samples', 'reference']),
                                  (serial, '', ['population']), (mpi, '', ['parallel'])]:
        for name in names:
            assert (folder / (name + '.tsv')).read_bytes() == (here / (prefix + name + '.tsv')).read_bytes()
    tally = Counter()
    for row in data('population'):
        case = row[0]
        base = serial / case
        full, first, last = [base / d for d in ('full', 'first', 'last')]
        native = (full / 'restart.rsdat').read_bytes()
        assert native == (last / 'restart.rsdat').read_bytes()
        assert hashlib.sha256(native).hexdigest() == final[case]
        for folder, version in [(first, row[12]), (full, row[13])]:
            assert (folder / 'restart.rsdat').read_bytes().startswith(f'NERDSS-RS {version} '.encode())
        for file in ('A.mol', 'B.mol', 'parms.inp'):
            assert (raw / case / file).read_bytes() == (adj / case / file).read_bytes() == (base / file).read_bytes()
        for name, index in [('copy_numbers', 0), ('observables', 1)]:
            combined = table(full, name)
            assert table(first, name) + table(last, name)[2:] == combined
            for source, expected in [(raw, stock), (adj, series)]:
                rows = table(source / case / 'DATA', name)
                assert rows[-1] == rows[-2]
                if source == adj:
                    assert rows[:-1] == combined
                assert [','.join(r[1:]) for r in rows[-11:-1]] == [r[index] for r in expected[case]]
        assert streams(adj / case) == streams(full)
        assert (full / 'final_coords.xyz').read_bytes() == (adj / case / 'DATA/final_coords.xyz').read_bytes()
        frames = trajectory(full)
        assert [i for i, _ in frames] == list(range(11))
        saved = trajectory(adj / case / 'DATA', tally)
        assert len(saved) == len(frames)
        for (step, current), (time, prior) in zip(frames, saved):
            assert step == time and particles(current) == particles(prior), (case, step)
            if current != prior:
                # C++ writes before vacant slots are filled from the tail.
                assert step > 0 and len(current) < len(frames[step - 1][1]), (case, step)
                tally['order ' + case.split('-')[0]] += 1
            else:
                tally['ordered frames'] += 1
        assert frames[:5] == trajectory(first) and frames[4:] == trajectory(last)
        assert [len(body) for _, body in frames] == [34] + [
            sum(map(int, count.split(','))) * 2 for count, _ in series[case]]
    print('1408 trajectory frames', dict(tally))
    for case, mode, part, _, _, n, sha in segments:
        out = files(mpi / f'model-{case}' / f'{mode}-{part}')
        assert len(out) == int(n) and out == files(serial / case / part)
        assert hashlib.sha256(out[Path('restart.rsdat')]).hexdigest() == sha


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    results = check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]), *results)
    print('128 models, 1280 samples, 896 MPI segments,',
          sum(int(r[5]) for r in results[-1]), 'files')
