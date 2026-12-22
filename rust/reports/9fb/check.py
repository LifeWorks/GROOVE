"""Check the prespecified P11 rotation family and optional PBS originals."""
import hashlib
from pathlib import Path
import sys

from compare import compare

here = Path(__file__).resolve().parent
revision = '7dda7002a95206c0886c3d9bea22083bbedcad4b'


def check(raw=None):
    table = here/'metrics.tsv'
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 2
    for line in lines:
        sha, file = line.split()
        assert hashlib.sha256((here/file).read_bytes()).hexdigest() == sha
    result, ok = compare(table)
    assert ok and result == (here/'intervals.tsv').read_text()
    rows = [r.split('\t') for r in table.read_text().splitlines()]
    assert [sum(r[i] == '1023' for r in rows) for i in [1, 7]] == [7481, 7486]
    if raw is None:
        return
    job = raw/'317859.bcm11'
    log = (job/'job.log').read_text().splitlines()
    assert log[0] == 'Testing '+revision and log[-1] == 'exit=0'
    for n in [1, 2, 4]:
        assert (job/f'metrics-{n}.tsv').read_bytes() == table.read_bytes()
    assert (job/'intervals.tsv').read_text() == result
    assert (here/'inputs.sha256').read_bytes() == (job/'inputs.sha256').read_bytes()
    for line in (here/'inputs.sha256').read_text().splitlines():
        digest, name = line.split()
        assert hashlib.sha256((job/'input'/name).read_bytes()).hexdigest() == digest


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
    print('8192 paired seeds, 17/17 intervals, 7481 and 7486 continuous dimers')
