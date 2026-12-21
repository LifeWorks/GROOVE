"""Validate the pinned anchor trajectories and optionally the generating jobs."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
fixtures = here.parents[1]/'tests/fixtures/long_anchor/replayed'
ci = '07f9a567c5532431fe7f584a3a12527054501231'
base = '3bda2f2ff1fd9819ce70e82c8d5e85193b81c6f9'


def check():
    with (here/'replay.tsv').open() as file:
        rows = list(csv.reader(file, delimiter='\t'))[1:]
    assert len(rows) == 16
    assert {int(r[0]) for r in rows} == {37792,49258,39269,70465,51289,65640,75000,
                                        43391,44650,67266,67267,52558,69817,70743,71153,72929}
    changed = {}
    for step, digest, sha, count, largest in rows:
        raw = (fixtures/(step+'.rsdat')).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == sha
        header, state, _ = raw.split(b'\n', 2)
        assert header.decode() == 'NERDSS-RS 15 '+digest
        assert state.decode().split()[1] == step
        assert 0 <= float(largest) <= 1e-13 and int(count) >= 0
        if int(count):
            assert float(largest) > 0
            changed[int(step)] = int(count)
        else:
            assert float(largest) == 0
    assert changed == {37792: 1, 67266: 2, 67267: 3, 69817: 1}
    return rows


def original(root, rows):
    for n, rev in [(317158, base), (317160, ci)]:
        directory = root/f'{n}.bcm11'
        log = (directory/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if n == 317158:
            assert 'Driver 5dd6e2449b4ab3904bac2a77556068c8184b51e9\n' in log
            for step, digest, sha, *_ in rows:
                assert f'{step} NERDSS-RS 15 {digest}\n' in log
                assert hashlib.sha256((directory/'expected'/(step+'.rsdat')).read_bytes()).hexdigest() == sha
        else:
            assert 'test assembly::cluster::tests::long_anchor_replays ... ok\n' in log
            assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == 582


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    rows = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), rows)
    print('16 exact reference files, Ubuntu 12 exact and 4 with 7 floating differences')
