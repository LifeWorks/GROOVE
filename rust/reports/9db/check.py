"""Check signed observations independently from the two-channel reference."""
import csv
from pathlib import Path
import hashlib
import re
import sys

here = Path(__file__).resolve().parent
solver = 'fc2723ea1b7c86478d9a9ebc4ccbf4afe1bec646'
driver = '6dcbcc83fd351c0eea8d78945e8242dbb1e09753'


def read(path, sep='\t'):
    with path.open() as f:
        return list(csv.reader(f, delimiter=sep))


def check():
    names = 'convert reverse back zero-back equal-back swap separated unequal swap-separated weighted'.split()
    needed = {(shape, kind, str(seed)) for shape in ['box', 'sphere'] for kind in names for seed in range(1, 5)}
    observations = {}
    rows = read(here/'results.tsv')[1:]
    for row in rows:
        shape, kind, seed, net, direct, ref, moves = row[:7]
        needed.remove((shape, kind, seed))
        assert net == 'same' and row[7:14] == ['same']*7
        assert ref == ('geometry' if shape == 'sphere' and kind not in ('convert', 'swap')
                       else 'explicit' if kind in names[1:5] else 'counted')
        times = [] if moves == '-' else list(map(int, moves.split(',')))
        assert times == sorted(set(times)) and all(1 <= t <= 10 for t in times)
        start = int(kind in ('back', 'equal-back', 'zero-back'))
        values = [0]
        for t in range(1, 11):
            values.append(1-2*start-values[-1] if t in times else values[-1])
        changes = [b-a for a,b in zip(values, values[1:])]
        assert list(map(int, row[14:])) == [min(values), max(values), changes.count(1), changes.count(-1)]
        assert direct == ('diff' if -1 in changes else 'same')
        observations['-'.join(row[:3])] = values
    assert not needed and len(rows) == 80
    assert [sum(int(r[i]) for r in rows) for i in (16,17)] == [42,12]
    assert sum(r[4] == 'same' for r in rows) == 69 and sum(r[14] == '-1' for r in rows) == 9
    segments = read(here/'parallel.tsv')[1:]
    needed = {(case, part) for case in observations for part in ('full', 'first', 'last')}
    signatures = {}
    for case, mode, part, ranks, threads, count, sha in segments:
        needed.remove((case, part))
        assert mode == ('full' if part == 'full' else 'contacts')
        assert (ranks, threads) == (('2', '2') if part == 'last' else ('4', '1'))
        assert count == '14' and re.fullmatch('[0-9a-f]{64}', sha)
        assert signatures.setdefault((case, part == 'first'), sha) == sha
    assert not needed
    return observations, segments


def original(root, observations, segments):
    def job(n):
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text().splitlines()
        assert log[0] == 'Testing '+solver and log[-1] == 'exit=0'
        if n in (317163, 317164):
            assert log[1] == 'Driver '+driver
            assert log[2] == ('Source 317103.bcm11' if n == 317163 else 'GUI job 317163.bcm11')
        return folder
    for n, total in [(317161, 584), (317165, 495)]:
        log = (job(n)/'job.log').read_text()
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == total
    serial, mpi = job(317163), job(317164)
    for name, folder in [('results.tsv', serial), ('parallel.tsv', mpi)]:
        assert (folder/name).read_bytes() == (here/name).read_bytes()
    obs = 'observables_time.dat'
    for case, expected in observations.items():
        source = serial/case
        data = read(source/'full'/obs, ',')
        assert data[0] == ['Time (s)', 'net']
        assert [int(r[1]) for r in data[1:]] == expected
        assert read(source/'first'/obs, ',') == data[:6]
        assert read(source/'last'/obs, ',') == [data[0], *data[5:]]
        adjusted = read(source/'adjusted/DATA'/obs, ',')
        assert adjusted[-1] == adjusted[-2]
        assert adjusted[:-1] == read(source/'adjusted/rs'/obs, ',')
        for values, (t, value) in zip(adjusted[-11:-1], data[2:]):
            channels = dict(zip(adjusted[0], values))
            assert t == channels['Time (s)']
            assert int(value) == int(channels['up']) - int(channels.get('down', 0))
    for case, mode, part, _, _, count, sha in segments:
        before, after = serial/case/part, mpi/('model-'+case)/(mode+'-'+part)
        files = lambda d: {p.relative_to(d) for p in d.rglob('*') if p.is_file()}
        names = files(before)
        assert len(names) == int(count) and names == files(after)
        assert all((before/f).read_bytes() == (after/f).read_bytes() for f in names)
        assert hashlib.sha256((before/'restart.rsdat').read_bytes()).hexdigest() == sha


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    results = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), *results)
    print('80 native splits, 42 forward and 12 reverse changes, 69 direct matches, 240 MPI segments')
