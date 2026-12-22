"""Validate the two recorded P11 samples and compare optional PBS originals."""
import csv
import gzip
import hashlib
import io
from pathlib import Path
import re
import runpy
import sys

from compare import compare, outcomes, limits, models
from measure import replay

here = Path(__file__).resolve().parent
before = '1f6259bb1ac99a51ba84a8a7f0f1447aef4d613c'
solver = '10f305459ebdab0977e1b78cc8f70454b8bc6635'
initial = 'cd04aa9921510547f0bdb3c32fb1c6a5bcf6b8a7'
collector = 'f5136e3c7fbb20e5d63f4a0c0922d5ec7294e299'
digests = {'axial':'9337faea3ed23cb60fad22c1d0bea4a35ec248ce1ca818b86b65236efb4a3ee8',
           'mixed':'28fae51e51c693acf23a6cb90a1e9e40d104aef2797f8939607ac3d0f81ffe98'}


def table(name):
    with (here/f'{name}.tsv').open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def check():
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 6
    for line in lines:
        digest, name = line.split()
        assert hashlib.sha256((here/name).read_bytes()).hexdigest() == digest
    expected = {(m,k,w) for m in models for k in outcomes
                for w in (['paired','serial','distributed'] if k in ('free_A','free_R','motion') else ['paired'])}
    for row in table('intervals'):
        expected.remove((row['model'],row['metric'],row['method']))
        bound = limits[outcomes.index(row['metric'])]
        assert bound == float(row['margin']) and row['pass'] == '1'
        assert -bound < float(row['lower']) < float(row['delta']) < float(row['upper']) < bound
    assert not expected
    assert len((here/'prefix.tsv').read_text().splitlines()) == 109
    hits = table('certain')
    assert len(hits) == 43 and all(float(r['threshold']) >= 1 and r['model']=='axial' for r in hits)
    assert [hits[0][k] for k in ('seed','step','threshold')] == ['30110','10','1.2938056438']
    summary = table('summary')
    assert [r['model'] for r in summary] == models
    assert [[int(r[k]) for k in 'seeds bind release dimer certain retried restored'.split()]
            for r in summary] == [[32768,47183,30003,134434,43,20954,0],[32768,26814,18632,83839,0,5368,0]]
    assert all(float(r['max_error']) < 2e-13 for r in summary)
    for case in ['lines','soluble']:
        data = table(case)
        assert len(data) == 32
        results = {}
        for r in data:
            key = r['promoter'],r['seed']
            assert results.setdefault(key, r['sha256']) == r['sha256']
        assert len(results) == 8
    assert all((here/f'{name}.tsv.gz').is_file() for name in models)


def raw(root):
    def verify(n, rev, status=0):
        p = root/f'{n}.bcm11'
        log = (p/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.splitlines()[-1] == 'exit='+str(status)
        return p, log
    first, log = verify(317914, before, 1)
    assert 'distributed seed 30110: invalid weighted fiber encounter' in log
    planes, log = verify(317915, before, 1)
    for name in ['flat','combined','intervals']:
        assert (planes/f'{name}.tsv').read_bytes() == (here.parent/'9fd'/f'{name}.tsv').read_bytes()
    for n, count in [(317920,694),(317922,600)]:
        _, log = verify(n, solver)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    for n, label in [(317924,'soluble'), (317926,'lines')]:
        job, log = verify(n, solver)
        assert 'Verified 32 cross-mode splits and 8 returns to serial' in log
        assert (job/'results.tsv').read_bytes() == (here/f'{label}.tsv').read_bytes()
    tracks, _ = verify(317923, solver)
    results = io.StringIO()
    runpy.run_path(str(here.parent/'9fg/measure.py'))['matrix'](tracks, results)
    assert results.getvalue() == (here.parent/'9fg/tracks.tsv').read_text()
    job, _ = verify(317919, solver)
    for mode in models:
        with gzip.open(here/f'{mode}.tsv.gz') as f:
            records = f.read()
        assert hashlib.sha256(records).hexdigest() == digests[mode]
        for n in [1,2,4]:
            assert (job/f'{mode}-{n}.tsv').read_bytes() == records
        for line in (here/f'{mode}.sha256').read_text().splitlines():
            sha, name = line.split()
            assert hashlib.sha256((job/f'input-{mode}'/name).read_bytes()).hexdigest() == sha
        if mode == 'axial':
            prefix = (first/'axial-1.tsv').read_bytes()
            assert prefix == (here/'prefix.tsv').read_bytes() and records.startswith(prefix)
    text, passed = compare(here)
    assert passed and text == (here/'intervals.tsv').read_text() == (job/'intervals.tsv').read_text()
    old, log = verify(317932, initial, 1)
    assert "('mixed', 30005," in log
    assert (old/'9fh/certain.tsv').read_bytes() == (here/'certain.tsv').read_bytes()
    latest, _ = verify(317934, collector)
    hits, summary = io.StringIO(), io.StringIO()
    replay(here, hits, summary)
    for name, f in [('certain', hits), ('summary', summary)]:
        assert f.getvalue() == (here/f'{name}.tsv').read_text() == (latest/f'9fh/{name}.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        raw(Path(sys.argv[1]))
    print('Two 32768-seed comparisons, 28/28 intervals, 43 certain axial captures')
