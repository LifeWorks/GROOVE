"""Check the archived XYZ matrix and optionally all PBS outputs."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
rev = '96e9f283921364b99e9f644c4287fa4331c89db0'
driver = '31e5e6ba265d9e673b87e700d06fd677a52f5d9a'


def check():
    with (here/'xyz.tsv').open() as file:
        rows = list(csv.reader(file, delimiter='\t'))[1:]
    with (here.parent/'9cw/models.tsv').open() as file:
        gui = [row[0] for row in list(csv.reader(file, delimiter='\t'))[1:]]
    cases = 'convert reverse back zero-back equal-back swap separated unequal swap-separated weighted rotate stationary'
    contacts = [f'{shape}-{name}-{seed}' for shape in ('box', 'sphere') for name in cases.split()
                for seed in range(1, 17 if name in ('rotate', 'stationary') else 5)]
    required = {('gui', name, mode) for name in gui for mode in ('cpp', 'rust')}
    required.update(('contact', name, mode) for name in contacts for mode in ('rust', 'control'))
    required.update(('templates', name, 'rust') for name in ('implicit', 'rigid'))
    end = {'growth': 10, 'zero': 10, 'reuse': 7, 'empty': 7}
    for case, n in end.items():
        required.add(('independent', case, 'rust'))
        required.update(('independent', case, f'cpp-{step}') for step in range(1, n))
    signatures = {}
    for group, case, variant, frames, points, lengths, repeat, code, normalized, csv_ok, pdb, sha in rows:
        required.remove((group, case, variant))
        assert [code, normalized, csv_ok, pdb] == ['0', 'same', 'ok', 'ok']
        assert re.fullmatch('[a-f0-9]{64}', sha) and int(points) >= 0
        assert int(repeat) == int(variant != 'rust')
        repairs = 0
        count = 11
        if group == 'independent':
            count = end[case]+1
            if variant != 'rust':
                split = int(variant.split('-')[1])
                count = end[case]-split
                if case in ('growth', 'reuse'):
                    repairs = count
                elif case == 'empty':
                    repairs = int(split < 4)
        elif group in ('gui', 'contact'):
            if case in ('sink', 'labeled-sink'):
                repairs = 2 if variant == 'cpp' else 0
            else:
                assert signatures.setdefault((group, case), sha) == sha
        assert (int(frames), int(lengths)) == (count, repairs)
    assert not required and len(rows) == 358 and len(signatures) == 159
    assert [sum(int(r[i]) for r in rows) for i in range(3, 7)] == [3734, 41081, 73, 191]
    return rows


def original(root, rows):
    def job(n):
        directory = root/f'{n}.bcm11'
        lines = (directory/'job.log').read_text().splitlines()
        assert lines[0] == 'Testing '+rev and lines[-1] == 'exit=0'
        return directory
    source = job(317151)
    lines = (source/'job.log').read_text().splitlines()
    assert lines[1] == 'Driver '+driver
    assert [l for l in lines if l.startswith('Source ')] == [
        f'Source {n}.bcm11' for n in (317144, 317103, 317146)]
    assert (source/'xyz.tsv').read_bytes() == (here/'xyz.tsv').read_bytes()
    for row in rows:
        out = source/'outputs'/'-'.join(row[:3])
        trajectory = (out/'clean.xyz').read_bytes()
        assert hashlib.sha256(trajectory).hexdigest() == row[-1]
        assert len(trajectory.splitlines()) == 2*int(row[3])+int(row[4])
        assert len((out/'rows.csv').read_bytes().splitlines()) == int(row[4])+1
        assert (out/'last.pdb').read_bytes().endswith(b'END\n')
    log = (job(317150)/'job.log').read_text()
    assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', log, re.M))) == 493


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    rows = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), rows)
    print('358 inputs, 3734 normalized frames, 41081 coordinate rows, 73 lengths, 191 terminal repeats')
