"""Check saved PBS output without needing the cluster or a Rust toolchain."""
import csv
import math
from pathlib import Path
from statistics import median
import sys


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(directory, maximum):
    if (directory/'job.log').exists():
        require((directory/'job.log').read_text().splitlines()[-1] == 'exit=0', 'unfinished job')
    widths = [str(2**i) for i in range(maximum.bit_length())]
    require(int(widths[-1]) == maximum and maximum in (4, 8, 16, 32, 64), 'invalid maximum')
    checkpoints = rows(directory/'restarts.tsv')
    require([(r['model'], r['threads']) for r in checkpoints] ==
            [(m, t) for m in ('growth', 'large') for t in widths], 'incomplete restart sweep')
    for model in ('growth', 'large'):
        digests = {r['sha256'] for r in checkpoints if r['model'] == model}
        require(len(digests) == 1 and len(digests.pop()) == 64, 'restart digest mismatch')
    modes = ['serial'] + widths
    times = rows(directory/'timings.tsv')
    results = rows(directory/'results.tsv')
    require([r['mode'] for r in results] == modes, 'missing result')
    require(len(times) == 5*len(modes), 'timing count mismatch')
    hashes = {}
    for row in (directory/'digests.sha256').read_text().splitlines():
        digest, name = row.split()
        require(name not in hashes and len(digest) == 64, 'duplicate or invalid file digest')
        hashes[name] = digest
    require(len(hashes) == 2*len(modes), 'missing output digests')
    pairs = None
    reference = {}
    for row in results:
        mode = row['mode']
        count = int(mode) if mode != 'serial' else 1
        for suffix in ('.rsdat', '.pairs'):
            require(hashes[mode+suffix] == hashes['serial'+suffix], 'different numerical result')
        block = [r for r in times if r['mode'] == mode]
        require([int(r['block']) for r in block] == list(range(1, 6)), 'missing block')
        require(all(int(r['particles']) == 65536 and int(r['pairs']) > 0 for r in block), 'work size')
        counts = [int(r['pairs']) for r in block]
        pairs = counts if pairs is None else pairs
        require(counts == pairs and int(row['peak_kib']) > 0, 'workload or memory mismatch')
        for kernel in ('motion', 'search'):
            seconds = median(float(r[kernel+'_s']) for r in block)
            speedup = reference.setdefault(kernel, seconds)/seconds
            for suffix, value in (('_s',seconds), ('_speedup',speedup), ('_efficiency',speedup/count)):
                require(math.isclose(value, float(row[kernel+suffix]), rel_tol=0, abs_tol=5.01e-7),
                        f'inconsistent {kernel} result in {mode}')
    print('Verified 1 through', maximum, 'workers in', directory)


if __name__ == '__main__':
    check(Path(sys.argv[1]), int(sys.argv[2]))
