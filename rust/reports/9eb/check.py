"""Verify native and deterministic MPI continuation tables and all source outputs."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='a1bed475c828570238b818ebeb93f1879f7051cb'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def older():
    ops={'after':'addC+off','last':'addC+editC+addD+off',
         'between':'editB+addC+off+addD+interval','before':'off+addC+editC+interval'}
    return {f'box-{kind}-{seed}-{suffix}':edits
            for kind in ('reverse','back','zero-back','equal-back')
            for seed in range(1,5) for suffix,edits in ops.items()}


def verify_rows(path,expected,totals):
    rows=read(path/'edits.tsv')
    segments=read(path/'parallel.tsv')
    old={}
    imported=[]
    for row in rows:
        key=row['case']
        t=int(row['start'])
        assert int(row['middle'])==(t+10)//2 and int(row['samples'])==11-t
        period=2 if 'interval' in row['edits'] else 5
        assert int(row['tables'])==sum(i in (t,10) or i%period==0 for i in range(t,11))
        if row['max_delta']!='-':
            imported.append(float(row['max_delta']))
        if key in expected:
            assert row['edits']==expected.pop(key) and t==1 and row['version']=='35'
        for part in ('first','full','last'):
            assert (key,part) not in old
            old[key,part]=row['first_sha' if part=='first' else 'full_sha']
    assert not expected and len(imported)==24 and imported.count(0.)==6 and max(imported)<=1e-13
    for r in segments:
        assert old.pop((r['case'],r['part']))==r['restart_sha256']
        assert (r['ranks'],r['threads'])==(('2','2') if r['part']=='last' else ('4','1'))
    assert not old
    counts=[sum(int(r[k]) for r in rows) for k in ('samples','tables')]
    assert [len(rows),len(segments),*counts,sum(int(r['files']) for r in segments)]==totals
    print('Native runs, parallel segments, samples, transition tables and matched files',*totals)
    return rows,segments


def job(root,n,commit,total=0):
    path=root/f'{n}.bcm11'
    log=(path/'job.log').read_text()
    assert log.startswith('Testing '+commit+'\n') and log.endswith('exit=0\n')
    if total:
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    return path


def verify_outputs(root,path,rev,first,second,rows,segments):
    serial=job(root,first,rev)
    mpi=job(root,second,rev)
    for d,name,sources in [(serial,'edits.tsv',[317146,317163]),(mpi,'parallel.tsv',[first])]:
        assert sha(d/name)==sha(path/name)
        log=(d/'job.log').read_text().splitlines()
        assert log[1]=='Driver '+rev
        assert [s for s in log if s.startswith('Source ')]==[f'Source {n}.bcm11' for n in sources]
    def files(folder):
        return {f.relative_to(folder):sha(f) for f in folder.rglob('*') if f.is_file()}
    for r in rows:
        folder=serial/r['case']
        actual=files(folder/'full')
        assert len(actual)==int(r['files']) and actual==files(folder/'staged')
        assert actual[Path('restart.rsdat')]==r['full_sha']
        if r['max_delta']!='-':
            assert files(folder/'import')==files(folder/'converted-add')
        if r['case'].endswith('-undo'):
            original=files(folder/'unchanged')
            for state in (actual,original):
                del state[Path('restart.rsdat')]
            assert actual==original
    for r in segments:
        name,part=r['case'],r['part']
        actual=files(mpi/f'{name}-{part}')
        assert len(actual)==int(r['files']) and actual==files(serial/name/part)
        assert actual[Path('restart.rsdat')]==r['restart_sha256']
    print('Original serial continuations, split checkpoints and parallel output files verified')


def check():
    assert sha(here/'edits.tsv')=='1e9f381c5b4bb21cdfd9a13a0871038b06178a5ab008642f7a74225576469cea'
    assert sha(here/'parallel.tsv')=='d0ce672ac6a17ad00df8cd9e92a5d41dc3e3ec1a8a85547d2bbec4f5039be271'
    return verify_rows(here,older(),[200,600,1920,752,8744])


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    result=check()
    if len(sys.argv)>1:
        root=Path(sys.argv[1])
        job(root,317394,rev,626)
        job(root,317395,rev,537)
        verify_outputs(root,here,rev,317393,317398,*result)
