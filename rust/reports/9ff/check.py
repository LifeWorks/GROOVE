"""Check independent axis and time increment evidence and the earlier failure."""
import csv
import gzip
import hashlib
from pathlib import Path
import sys

from compare import compare, items, limits

here = Path(__file__).resolve().parent
revision = 'a88834bdd4f33490ac63ed714ca49ef720aa2202'
digest = '4a7889a5bb9d5cb4fa3e3b82e9c4e66d1e9c213137cc58779d0e4fe0cf2087a7'


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    prior = rows(here.parent/'9fd/intervals.tsv')
    assert len(prior) == 28
    assert [(r['model'],r['metric'],r['method']) for r in prior if r['pass'] != '1'] == [
        ('combined','free_R','paired')]
    data = rows(here/'intervals.tsv')
    assert len(data) == 21
    expected = {(name, kind) for name in items for kind in ['paired','serial','distributed']}
    for row in data:
        expected.remove((row['metric'], row['method']))
        bound = limits[items.index(row['metric'])]
        assert bound == float(row['margin']) and row['pass'] == '1'
        assert -bound < float(row['lower']) < float(row['delta']) < float(row['upper']) < bound
    assert not expected
    assert (here/'metrics.tsv.gz').is_file()


def verify(root):
    p = root/'317899.bcm11'
    log = (p/'job.log').read_text().splitlines()
    assert log[0] == 'Testing '+revision and log[-1] == 'exit=0'
    for line in (here.parent/'9fd/combined.sha256').read_text().splitlines():
        sha, name = line.split()
        assert hashlib.sha256((p/'input'/name).read_bytes()).hexdigest() == sha
    with gzip.open(here/'metrics.tsv.gz') as f:
        raw = f.read()
    assert len(raw.splitlines()) == 65536
    assert hashlib.sha256(raw).hexdigest() == digest
    for n in (1,2,4):
        assert (p/f'metrics-{n}.tsv').read_bytes() == raw
    text, passed = compare(here/'metrics.tsv.gz')
    assert passed and text == (here/'intervals.tsv').read_text() == (p/'intervals.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]))
    print('Independent 9ff sample, 65536 seeds, 21/21 intervals. Retained original 9fd result 27/28.')
