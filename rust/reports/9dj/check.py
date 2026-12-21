"""Replay the independent P9 rules and inspect archived rank and split totals."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
solver = 'f39b6366670d7920faa26f11d452d748bf3bca8b'
driver = 'cbd3886192b318caea5566b65e1f9e7230e52788'


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    single = here/'domains.tsv'
    assert hashlib.sha256(single.read_bytes()).hexdigest() == '674de48820e0262f7ede415a58bb4313b1fe71300c1ed4ddc77a8ab04f9e379d'
    assert len(read(single)) == 16 and sum(int(r['cycle']) for r in read(single)) == 12
    rows = read(here/'rules.tsv')
    layouts = {'one': (1, 1, 0, 32), 'two': (2, 1, 0, 32), 'four': (4, 1, 0, 32),
               'yz': (4, 1, 0, 32), 'hybrid': (2, 2, 0, 32), 'balanced': (4, 1, 0, 32),
               'first': (4, 1, 0, 1), 'down': (2, 2, 1, 32), 'serial': (1, 1, 8, 32),
               'up': (4, 1, 16, 32), 'same': (4, 1, 24, 32)}
    want = {(kind, str(seed), layout) for kind in ('three', 'reversed', 'sparse')
            for seed in (1, 17, 123, 832) for layout in layouts}
    samples = {}
    digests = {}
    for row in rows:
        variant, seed, label = [row[k] for k in ('model', 'seed', 'layout')]
        key = variant, seed, label
        want.remove(key)
        assert tuple(int(row[k]) for k in ('ranks', 'threads', 'first', 'last')) == layouts[label]
        props, aa, ar, rr, cross, off, moved, history = [
            int(row[k]) for k in ('proposals', 'AA', 'AR', 'RR', 'cross', 'releases', 'migrations', 'histories')]
        assert min(props, aa, ar, rr, cross, off, moved, history) >= 0
        assert props >= aa+ar+rr >= cross and (variant != 'sparse' or rr == 0)
        assert row['ranks'] != '1' or cross == moved == 0
        if label == 'first':
            assert props > aa+ar+rr and aa == 1 and off == 0
        if label == 'four':
            assert cross > 0 and moved > 0 and off > 0
        sha = tuple(row[k+'_sha256'] for k in ('frames', 'events', 'histories'))
        assert all(re.fullmatch('[a-f0-9]{64}', x) for x in sha)
        summary = [props, aa, ar, rr, off, history, sha]
        group = variant, seed, row['first'], row['last']
        assert summary == digests.setdefault(group, summary)
        samples[key] = list(row.values())[1:]
    assert not want
    for (variant, seed, tag), sample in samples.items():
        if variant == 'reversed':
            assert sample == samples['three', seed, tag]
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows) == 3396
    assert sum(int(r['histories']) for r in rows) == 113
    for variant in ('three', 'sparse'):
        primary = [r for r in rows if r['model'] == variant and r['layout'] == 'four']
        print(variant, {k: sum(int(r[k]) for r in primary)
                        for k in ('proposals', 'AA', 'AR', 'RR', 'cross', 'releases', 'migrations')})
    return rows


def verify(root, rows):
    def job(n):
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text().splitlines()
        assert log[0] == 'Testing '+solver and log[-1] == 'exit=0'
        return folder, log
    for n, total in [(317260, 602), (317261, 513)]:
        _, log = job(n)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', '\n'.join(log), re.M))) == total
    old = (root/'317020.bcm11/domains.tsv').read_bytes()
    assert old == (job(317259)[0]/'domains.tsv').read_bytes() == (here/'domains.tsv').read_bytes()
    src, log = job(317262)
    assert log[1] == 'Driver '+driver
    assert (src/'rules.tsv').read_bytes() == (here/'rules.tsv').read_bytes()
    # Use the exact pinned driver from the job, including its original
    # layout choices, when re-deriving votes, positions and shard weights.
    scripts = src/'source/rust/pbs'
    path = scripts/'domain_rules.py'
    assert hashlib.sha256(path.read_bytes()).hexdigest() == 'eb186f3dedfe3a527093ad9e9608fd58d3a56ecdb5bce613a9020fe027a4f734'
    sys.path.insert(0, str(scripts))
    import domain_rules
    assert [list(map(str, row)) for row in domain_rules.matrix(src)] == [list(r.values()) for r in rows]


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    rows = check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]), rows)
    print('16 original runs, 132 competition runs, 3396 frames, 113 checkpoint history entries')
