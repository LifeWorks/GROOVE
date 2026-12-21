"""Replay the predeclared contact comparison and verify the three layouts."""
import hashlib
from pathlib import Path
import re
import sys
from compare import compare

here = Path(__file__).resolve().parent
first = '2c989376995b9c7ff8d60b562b29bcbb86b24cea'
rev = '180d75c3804be87cf1465e2c1d916c45f01f192c'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'protocol.md') == '10b333f407567cc6c75eed36922841f2e61148837a358bf52f2863e2aa08dccb'
    assert sha(here/'metrics.tsv') == '0fdfaca78d4c18e7621b12e320f28373cdc32a465e4c93a00befa0990ade7935'
    assert sha(here/'intervals.tsv') == '463d3c24e6935ee8fa38924f6b021df42026ef14df4a4b7a1e704733801b1e42'
    results, passed = compare(here/'metrics.tsv')
    assert results == (here/'intervals.tsv').read_text() and passed
    print('24576 paired measurements, 20 prespecified intervals passed')


def verify(root):
    for job in (317322,317323,317324):
        folder = root/f'{job}.bcm11'
        log = (folder/'job.log').read_text()
        assert log.startswith('Testing '+(rev if job==317324 else first)+'\n')
        if job==317322:
            assert 'L distributed seed 10001: distributed run reached its final step' in log
            assert log.endswith('exit=1\n') and (folder/'metrics-1.tsv').stat().st_size == 0
            continue
        assert log.endswith('exit=0\n')
        if job==317323:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==613
    for case in ('L','H','Bond'):
        old = (root/'317322.bcm11/input'/f'{case}.inp').read_text()
        new = (folder/'input'/f'{case}.inp').read_text()
        assert 'nItr=10\n' in old and new==old.replace('nItr=10\n','nItr=11\n')
    for n in (1,2,4):
        assert sha(folder/f'metrics-{n}.tsv')==sha(here/'metrics.tsv')
    assert sha(folder/'intervals.tsv')==sha(here/'intervals.tsv')
    print('Three matching layouts, unchanged seeds and inputs with the one duration correction')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
