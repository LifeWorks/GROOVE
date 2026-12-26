"""Extract table hashes and the precise returned clock from existing PBS records."""
import csv
import hashlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
PBS = HERE.parents[2] / 'target' / 'pbs'


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def job(number):
    return PBS / f'{number}.bcm11'


def clock(path):
    with path.open('rb') as stream:
        lines = [next(stream).decode('ascii') for _ in range(10)]
    fields = dict(line.strip().split(' = ') for line in lines if ' = ' in line)
    return fields['currItr'], fields['currSimTime (s)'], fields['timestep']


def collect():
    references = rows(HERE.parent / '9ta/comparison.tsv')
    receipts = rows(HERE.parent / '9va/receipts.tsv')
    by_job = {int(r['job']): r for r in receipts}
    with (HERE / 'tables.tsv').open('w') as stream:
        print('job', 'test', 'file', 'expected', 'observed', 'match', sep='\t', file=stream)
        for n in range(374212, 374218):
            r = by_job[n]
            assert (r['state'], r['exit']) == ('F', '0')
            files = {f['file']: f['expected'] for f in references if f['test'] == r['test']}
            assert files.keys() == {p.name for p in job(n).glob('*.tsv')}
            for name, expected in sorted(files.items()):
                observed = hashlib.sha256((job(n) / name).read_bytes()).hexdigest()
                assert (expected != observed) == (n == 374212 and name == 'exchange.tsv')
                print(n, r['test'], name, expected, observed, int(expected == observed),
                      sep='\t', file=stream)
            if n > 374212:
                tests = [line for line in (job(n) / 'job.log').read_text().splitlines()
                         if line.startswith('test ') and line.endswith(' ... ok')]
                assert len(tests) == 9
                (HERE / f'{n}.txt').write_text('\n'.join(tests) + '\n')
    assert len(rows(HERE / 'tables.tsv')) == 39
    for n in (360294, 374212):
        (HERE / f'{n}.tsv').write_bytes((job(n) / 'exchange.tsv').read_bytes())
    before, after = [rows(HERE / f'{n}.tsv') for n in (360294, 374212)]
    assert len(before) == len(after) == 221
    (a, b), = [(a, b) for a, b in zip(before, after) if a != b]
    assert (a['case'], a['split'], a['path'], a['native'], a['variation']) == (
        'release', '4', 'back', 'same', 'exact')
    assert b == dict(a, native='diff', variation='time-origin')
    log = (job(374212) / 'job.log').read_text().splitlines()
    checks = [line for line in log if line.startswith('Verified v53 origin')]
    folders = sorted(job(374212).glob('model-*'))
    assert len(checks) == len(folders) == 17
    with (HERE / 'clocks.tsv').open('w') as stream:
        print('model', 'start', 'first_s', 'dt_us', 'stop', 'outgoing_s', 'layout',
              'writer', 'returned_s', 'inner_equal', sep='\t', file=stream)
        for folder in folders:
            start, elapsed, dt = clock(folder / 'first-4/restart.dat')
            stop, seconds, current = clock(folder / 'outgoing-4/RESTARTS/restart10.dat')
            direct = (folder / 'direct/restart.rsdat').read_bytes().splitlines(keepends=True)
            back = (folder / 'back-4/restart.rsdat').read_bytes().splitlines(keepends=True)
            writer, layout, step, origin = back[1].decode('ascii').split()
            assert (start, stop, step) == ('4', '10', '10')
            assert float(dt) == float(current) == 0.1
            assert float(elapsed) == 4 * float(dt) * 1e-6
            assert float(origin) == float(seconds) == 6 * float(dt) * 1e-6 + float(elapsed)
            assert float(origin) != 10 * float(dt) * 1e-6
            assert back[0].split()[:2] == [b'NERDSS-RS', b'53']
            assert direct[0].split()[:2] == [b'NERDSS-RS', layout.encode()]
            assert back[2].split()[:2] == direct[1].split()[:2] == [writer.encode(), b'10']
            assert f'Verified v53 origin {folder.name} back-4 {layout} 10 {float(origin)}' in checks
            equal = direct[1:] == back[2:]
            if folder.name == 'model-release':
                assert equal
                for file, lines in [('direct', direct), ('back', back)]:
                    (HERE / f'release-{file}.txt').write_bytes(b''.join(lines))
            print(folder.name, start, elapsed, dt, stop, seconds, layout, writer, origin,
                  int(equal), sep='\t', file=stream)
    for name, count in [('identities', 132), ('independent', 30)]:
        paths = [job(n) / f'{name}.tsv' for n in (360294, 374212)]
        assert paths[0].read_bytes() == paths[1].read_bytes() and len(rows(paths[0])) == count


if __name__ == '__main__':
    collect()
