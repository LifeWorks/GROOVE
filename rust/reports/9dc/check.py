"""Check the order of the native edits and matching continuation segments."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
first = '813570a8024ef59c531d639e0a4334f5bbd1c008'
solver = 'ecf2d487e98bd29e95424485e39898579409cac0'
driver = '52e175cfb2b8c08c4b51851dd08116528859c6cc'
old = [(317189,'point_add',16), (317190,'dynamic_add',16), (317191,'macro_rates',48)]


def data(name):
    with (here/(name+'.tsv')).open() as file:
        return list(csv.reader(file, delimiter='\t'))[1:]


def check():
    for _, name, n in old:
        records = data(name)
        key, checks = (4,3) if name == 'macro_rates' else (3,7)
        assert len({tuple(r[:key]) for r in records}) == len(records) == n
        assert all(r[key+1:] == ['1']*checks for r in records)
    needed = {}
    for model in ('bind', 'macro'):
        for start in (1,4,8):
            for code, edits in [('add','addC'), ('rate-first','editPair+addC'),
                                ('add-first','addC+editPair+interval'), ('two','addC+editC+addD+interval')]:
                needed[f'{model}-{start}-{code}'] = start, edits, True
    for shape in ('box','sphere'):
        for kind in ('reverse','back','zero-back','equal-back'):
            for seed in range(1,5):
                variants = [('undo','editB+original'),('live','editB'),('off','off')]
                if shape == 'box':
                    variants.append(('extra','editB+addC+editC+addD+interval'))
                for suffix, edits in variants:
                    needed[f'{shape}-{kind}-{seed}-{suffix}'] = 1, edits, False
    signatures, errors = {}, []
    rows = data('edits')
    for case, start, middle, ops, tag, delta, n, times, files, a, b in rows:
        t, expected, incoming = needed.pop(case)
        assert (int(start),int(middle),ops) == (t,(t+10)//2,expected)
        assert tag == ('31' if ops == 'addC' else '35')
        if incoming:
            errors.append(float(delta))
            assert int(files) == 25-t
        else:
            assert delta == '-' and files == '14'
        interval = 2 if 'interval' in ops else 5
        assert int(times) == sum(i in (t,10) or i%interval == 0 for i in range(t,11))
        assert int(n) == 11-t
        assert all(re.fullmatch('[a-f0-9]{64}', value) for value in (a,b))
        for part in ('first','full','last'):
            signatures[case,part] = a if part=='first' else b
    assert not needed and len(rows)==136 and len(errors)==24 and errors.count(0.)==6
    assert min(errors)>=0 and max(errors)<=1e-13
    assert [sum(int(r[i]) for r in rows) for i in (6,7)]==[1280,464]
    segments = data('parallel')
    for case, part, ranks, threads, files, sha in segments:
        assert signatures.pop((case,part)) == sha
        assert (ranks,threads) == (('2','2') if part=='last' else ('4','1'))
        assert int(files)>=14
    assert not signatures and sum(int(r[4]) for r in segments)==6056
    return rows, segments


def original(root, rows, segments):
    def job(n,rev):
        path = root/f'{n}.bcm11'
        log = (path/'job.log').read_text().splitlines()
        assert log[0]=='Testing '+rev and log[-1]=='exit=0'
        return path
    for n, rev, total in [(317188,first,588),(317192,first,499),(317193,solver,588)]:
        log=(job(n,rev)/'job.log').read_text()
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M))) == total
    for n, name, _ in old:
        name += '.tsv'
        assert (job(n,first)/name).read_bytes() == (here/name).read_bytes()
    serial, mpi = job(317196,solver), job(317198,solver)
    for path, name, sources in [(serial,'edits.tsv',[317146,317163]),(mpi,'parallel.tsv',[317196])]:
        assert (path/name).read_bytes() == (here/name).read_bytes()
        log=(path/'job.log').read_text().splitlines()
        assert log[1]=='Driver '+driver
        assert [s for s in log if s.startswith('Source ')]==[f'Source {n}.bcm11' for n in sources]
    def contents(path):
        return {p.relative_to(path):p.read_bytes() for p in path.rglob('*') if p.is_file()}
    for row in rows:
        folder=serial/row[0]
        actual=contents(folder/'full')
        assert len(actual)==int(row[8]) and actual==contents(folder/'staged')
        if row[5]!='-':
            assert contents(folder/'import')==contents(folder/'converted-add')
        if row[0].endswith('-undo'):
            unedited=contents(folder/'unchanged')
            for state in (actual,unedited):
                del state[Path('restart.rsdat')]
            assert actual==unedited
    for case, part, _, _, count, sha in segments:
        files=contents(mpi/(case+'-'+part))
        assert len(files)==int(count) and files==contents(serial/case/part)
        assert hashlib.sha256(files[Path('restart.rsdat')]).hexdigest()==sha


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    records=check()
    if len(sys.argv)==2:
        original(Path(sys.argv[1]),*records)
    print('136 edit sequences, 24 C++ parents, 408 MPI segments and 6056 files, 80 prior controls')
