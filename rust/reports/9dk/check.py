"""Check every seed, the frozen intervals and the original P11 control."""
import hashlib
from pathlib import Path
import sys

from compare import compare

here = Path(__file__).resolve().parent
rev = '140a92e9dfab37fcc771cc323ebacfb349e0ed1c'
prior = '561566ae34a18b885fb9de3723186dcab412da87'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'protocol.md') == '583fb2c3aab8fcb9394697622476b8df3ba858497e4fbe4945da00fc0f758944'
    assert sha(here/'metrics.tsv') == '7bba21e98a05c96ac28d05d393b602fc19774dfb60bc75a741cf359b8e2def0e'
    intervals, passed = compare(here/'metrics.tsv')
    assert intervals == (here/'intervals.tsv').read_text() and passed


def verify(root):
    failed = root/'317263.bcm11'
    log = (failed/'job.log').read_text()
    assert log.startswith('Testing '+prior+'\n') and log.endswith('exit=101\n')
    assert 'chunks_exact_to_as_chunks' in log and not list(failed.glob('metrics*.tsv'))
    for n, samples, outcomes in [(317264, sha(here/'metrics.tsv'), sha(here/'intervals.tsv')),
                                 (317265, '43bfeb7657d510179af26aac91c0cf2bb2394396a8b0d31ab568ca1b323a6b13',
                                  'edda72e154f700b3f173306b9c96d644eb835e3fa0c426ff82cf63097f220f65')]:
        directory = root/f'{n}.bcm11'
        log = (directory/'job.log').read_text().splitlines()
        assert log[0] == 'Testing '+rev and log[-1] == 'exit=0'
        for ranks in (1, 2, 4):
            assert sha(directory/f'metrics-{ranks}.tsv') == samples
        assert sha(directory/'intervals.tsv') == outcomes
    for name in ('metrics-1.tsv', 'intervals.tsv'):
        assert (root/'317265.bcm11'/name).read_bytes() == (root/'317028.bcm11'/name).read_bytes()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check()
    if len(sys.argv) == 2:
        verify(Path(sys.argv[1]))
    print('8192 competing-rule seeds, 13 paired intervals within the frozen margins')
