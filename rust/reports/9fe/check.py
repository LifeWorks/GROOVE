"""Replay sparse and dense point outputs, snapshots and event streams."""
from pathlib import Path
import csv
import hashlib
import sys

here = Path(__file__).resolve().parent
revision = '8c31e49c55accf602c9e8e0858795d970b59e803'
jobs = dict(combined=317878, flat=317879, rotation=317880, bulk=317881)
counts = dict(combined=[48, 1164, 228, 300, 264, 410, 660, 162],
              flat=[80, 1940, 380, 1480, 1312, 664, 1100, 744],
              rotation=[80, 1940, 380, 2152, 1816, 664, 1100, 676],
              bulk=[96, 2328, 456, 2599, 2203, 762, 1320, 849])
tables = ['output', 'events', 'sparse', 'snapshots', 'joined']


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def aggregate(folder, files):
    return hashlib.sha256(''.join(f'{sha(p)} {p.relative_to(folder)}\n'
                                  for p in sorted(files)).encode()).hexdigest()


def check_files(job, row, event, snap, sparse):
    stem = Path(row['variant'])/row['seed']/row['case']
    folder = job/stem
    alt = job/'sparse'/stem
    assert sha(folder/'merged.tsv') == row['frames_sha256']
    assert sha(alt/'merged.tsv') == sparse['frames_sha256']
    assert sha(folder/'changes.dat') == sha(alt/'changes.dat') == event['sha256']
    assert len((folder/'changes.dat').read_text().splitlines()) == int(sparse['changes'])
    for rank in range(int(row['ranks'])):
        for name in [f'events-{rank}.tsv', f'DATA/assoc_dissoc_time_{rank}.dat']:
            assert sha(folder/name) == sha(alt/name)
    tables = [p for p in (folder/'DATA').glob('*') if 'assoc_dissoc' not in p.name]
    images = list((folder/'PDB').glob('*'))
    assert len(tables) == int(row['tables']) and len(images) == int(row['cifs'])
    assert aggregate(folder, tables+images) == row['files_sha256']
    files = list(folder.glob('restart-*/*'))+list(folder.glob('COMPLEXES/*.json'))
    assert len(files) == (1+int(row['ranks']))*int(snap['archives'])+int(snap['json'])
    assert aggregate(folder, files) == snap['files_sha256']


def check(root=None):
    joins = dict(combined=14, flat=26, rotation=26, bulk=30)
    verify(here, jobs, revision, counts, joins, root)


def verify(here, jobs, revision, counts, joins_by_mode, root):
    hashes = (here/'tables.sha256').read_text().splitlines()
    assert len(hashes) == len(jobs)*len(tables)
    for line in hashes:
        digest, name = line.split()
        assert sha(here/name) == digest
    for mode, n in jobs.items():
        refs = [here/f'{mode}-{k}.tsv' for k in tables]
        rows, events, sparse, snapshots, joins = map(read, refs)
        if root:
            job = root/f'{n}.bcm11'
            log = (job/'job.log').read_text().splitlines()
            assert log[:3] == ['Testing '+revision, 'Driver '+revision, 'EVENT_LOG=1 SNAPSHOTS=1 SPARSE=1']
            assert log[-1] == 'exit=0'
            if mode != 'bulk':
                assert 'Points '+mode in log
            for table, ref in zip(tables, refs):
                assert sha(job/f'{table}.tsv') == sha(ref)
        assert len(rows) == len(events) == len(sparse) == len(snapshots)
        assert len(joins) == joins_by_mode[mode]
        totals = [len(rows)]
        totals.extend(sum(int(r[k]) for r in sparse)
                      for k in ('steps', 'sampled', 'changes', 'unobserved_changes'))
        totals.extend(sum(int(r[k]) for r in snapshots) for k in ('archives', 'json', 'groups'))
        assert totals == counts[mode]
        seen, runs = {}, set()
        for r, e, s, g in zip(rows, events, sparse, snapshots):
            label = tuple(r[k] for k in ('variant', 'seed', 'case', 'ranks'))
            assert label not in runs
            runs.add(label)
            for part in [e, s, g]:
                assert label == tuple(part[k] for k in ('variant', 'seed', 'case', 'ranks'))
            a, b = int(r['start']), int(r['end'])
            assert int(s['steps']) == b-a+1
            assert int(s['sampled']) == len({a,b}|{t for t in range(a,b+1) if t % 7 == 0})
            assert int(s['changes']) == int(e['bonds'])+int(e['breaks'])
            assert int(s['unobserved_changes']) <= int(s['changes'])
            assert g['bonds'] == g['groups']
            assert s['events_sha256'] == e['sha256']
            if r['case'] == 'still' or r['variant'] == 'free':
                assert int(s['changes']) == 0
            key = r['variant'], r['seed'], a, b
            identity = r['frames_sha256'], s['frames_sha256'], e['sha256']
            assert seen.setdefault(key, identity) == identity
            if root:
                check_files(job, r, e, g, s)
        print(mode, totals)


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
