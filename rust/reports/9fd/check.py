"""Verify evidence including the prespecified failure. compare.py owns acceptance."""
from pathlib import Path
import csv
import hashlib
import io
import re
import sys

from compare import compare
from measure import replay

here = Path(__file__).resolve().parent
contact = 'c5feb8724a110f4d1858bdf9a7b397a0a8feb460'
threshold = '08c718736106346d1d86aca01cd5404bf439dcbd'
tests = '90f1c716cff7b10863965f6a02e093376b87370a'


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 7
    for line in lines:
        digest, path = line.split()
        assert sha(here/path) == digest
    table = rows(here/'intervals.tsv')
    assert len(table) == 28
    failed = [r for r in table if r['pass'] == '0']
    assert len(failed) == 1
    assert [failed[0][k] for k in ('model','metric','method','lower','upper','margin')] == [
        'combined','free_R','paired','-0.084770368','0.013702615','0.080000000']
    prefix = (here/'combined-prefix.tsv').read_bytes()
    assert len(prefix.splitlines()) == 66 and (here/'combined.tsv').read_bytes().startswith(prefix)
    motion = rows(here/'motion.tsv')
    assert len(motion) == 8
    assert sum(int(r['seeds']) for r in motion) == 65536
    assert max(float(r['largest_abs_error']) for r in motion) < 2e-14
    controls = rows(here/'controls.tsv')
    assert [r['prior'] for r in controls] == ['9cl', '9dk', '9fb']
    assert sum(int(r['cases']) for r in controls) == 37


def originals(root):
    def verify(n, rev, status=0):
        folder = root/f'{n}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.splitlines()[0] == 'Testing '+rev
        assert log.splitlines()[-1] == 'exit='+str(status)
        return folder, log
    for attempt in rows(here/'attempts.tsv'):
        p, log = verify(attempt['job'], attempt['revision'], 1)
        assert attempt['last_error'] in log.splitlines()
        for mode in ['combined','flat']:
            text = (here/f'{mode}.sha256').read_text()
            assert text == (p/f'{mode}.sha256').read_text()
            for digest, name in (line.split() for line in text.splitlines()):
                assert sha(p/f'input-{mode}'/name) == digest
        assert attempt['flat_sha256'] == sha(here/'flat.tsv')
        assert attempt['combined_sha256'] == sha(p/'combined-1.tsv')
        for n in [1,2,4]:
            assert sha(p/f'flat-{n}.tsv') == attempt['flat_sha256']
        if attempt['job'] == '317873':
            assert attempt['combined_sha256'] == sha(here/'combined-prefix.tsv')
        if attempt['job'] == '317883':
            for n in [1,2,4]:
                assert sha(p/f'combined-{n}.tsv') == sha(here/'combined.tsv')
            assert sha(p/'intervals.tsv') == sha(here/'intervals.tsv')
    for x in rows(here/'controls.tsv'):
        p, _ = verify(x['job'], threshold)
        assert x['intervals'] == sha(p/'intervals.tsv')
        for n in [1,2,4]:
            assert x['metrics'] == sha(p/f'metrics-{n}.tsv')
    for i, mode in enumerate(['flat', 'combined']):
        p, _ = verify(317876+i, contact)
        for table in ['rules.tsv', 'motion.tsv']:
            assert sha(p/table) == sha(root/f'{317867+i}.bcm11'/table)
    for n, rev, count in [(317874,contact,687), (317875,contact,596),
                          (317885,threshold,597), (317891,tests,690), (317892,tests,597)]:
        _, log = verify(n, rev)
        assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed; 0 failed', log, re.M))) == count
    _, log = verify(317884, threshold, 101)
    assert 'numerical_error_does_not_advance_rng_or_state' in log
    result, ok = compare(here)
    assert not ok and result == (here/'intervals.tsv').read_text()
    buffer = io.StringIO()
    replay(here, buffer)
    assert buffer.getvalue() == (here/'motion.tsv').read_text() == (root/'317893.bcm11/9fd/motion.tsv').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        originals(Path(sys.argv[1]))
    print('Archived 9fd result reproduced. 27/28 pass. Mixed free R paired equivalence remains unestablished (#208).')
