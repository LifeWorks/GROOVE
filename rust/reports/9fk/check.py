"""Recompute wall intervals and the independent physical replay on PBS."""
import csv
import gzip
import hashlib
import io
from pathlib import Path
import sys
from compare import compare, limits, outcomes
from measure import replay

here = Path(__file__).resolve().parent
revision = 'a87f866072ae95f2daa77f82bc0d22f01463e1b0'
collector = 'd3d68b21a812af9aaae0cc481cd6b6b576b0af0d'
digest = '2f5a29c105c2f1cdaea7c221f9320aa31cab272bba96b70a3dec383c5f4c957b'


def check():
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 2
    for row in lines:
        sha, name = row.split()
        assert hashlib.sha256((here/name).read_bytes()).hexdigest() == sha
    expected = {(metric,method) for metric in outcomes
                for method in (['serial','distributed','paired'] if metric.startswith('axis_') else ['paired'])}
    with (here/'intervals.tsv').open() as src:
        for row in csv.DictReader(src, delimiter='\t'):
            expected.remove((row['metric'],row['method']))
            limit = limits[outcomes.index(row['metric'])]
            assert float(row['margin']) == limit and row['pass'] == '1'
            assert -limit < float(row['lower']) < float(row['delta']) < float(row['upper']) < limit
            if row['metric'] == 'continuous':
                assert min(float(row[k]) for k in ['serial','distributed'])*16384 >= 2000
    assert not expected
    with (here/'summary.tsv').open() as src:
        record, = csv.DictReader(src, delimiter='\t')
    assert [int(record[k]) for k in ('seeds','free_wall','contact_wall','dimer_wall',
                                     'bind','release','retries','restored','certain')] == [
        16384,58271,29664,15120,14561,7146,2205,0,0]
    assert float(record['max_error']) < 3e-14
    assert (here/'sphere.tsv.gz').is_file()


def raw(root):
    def job(n, rev=revision, status=0):
        p = root/f'{n}.bcm11'
        log = (p/'job.log').read_text().splitlines()
        assert log[0] == 'Testing '+rev and log[-1] == 'exit='+str(status)
        return p
    source = job(317944)
    for row in (here/'sphere.sha256').read_text().splitlines():
        sha, name = row.split()
        assert hashlib.sha256((source/'input-sphere'/name).read_bytes()).hexdigest() == sha
    with gzip.open(here/'sphere.tsv.gz') as f:
        data = f.read()
    assert len(data.splitlines()) == 16384 and hashlib.sha256(data).hexdigest() == digest
    for n in [1,2,4]:
        assert (source/f'sphere-{n}.tsv').read_bytes() == data
    table, passed = compare(here/'sphere.tsv.gz')
    assert passed and table == (source/'intervals.tsv').read_text() == (here/'intervals.tsv').read_text()
    out = io.StringIO()
    replay(here/'sphere.tsv.gz', out)
    assert out.getvalue() == (here/'summary.tsv').read_text() == (job(317951,collector)/'9fk/summary.tsv').read_text()
    # The common measurement code also drives two earlier experiments.
    for n, stage, status, names in [(317945,'9fh',0,['axial','mixed']),(317946,'9fd',1,['flat','combined'])]:
        p = job(n,status=status)
        ref = here.parent/stage
        assert (p/'intervals.tsv').read_bytes() == (ref/'intervals.tsv').read_bytes()
        for mode in names:
            if stage == '9fh':
                with gzip.open(ref/f'{mode}.tsv.gz') as f:
                    old = f.read()
            else:
                old = (ref/f'{mode}.tsv').read_bytes()
            for ranks in [1,2,4]:
                assert (p/f'{mode}-{ranks}.tsv').read_bytes() == old


if __name__ == '__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv)==2:
        raw(Path(sys.argv[1]))
    print('16384 spherical seeds, 20/20 intervals, 14561 captures, 7146 releases, 15120 dimer reflections')
