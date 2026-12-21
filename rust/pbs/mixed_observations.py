"""Test observed state labels together with independent population edits."""
import csv
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys

exe, src, adj, mode=sys.argv[1:]
assert __debug__ and mode in ('check','probe')
root=Path.cwd()
raw,ref=Path(src),Path(adj)
obs,cn='observables_time.dat','copy_numbers_time.dat'


def read(path,file):
    with (path/file).open() as f:
        rows=list(csv.reader(f))
    if path.name=='DATA':
        assert rows[-1]==rows[-2]
        rows.pop()
    return rows


def streams(folder):
    out=[]
    for i in range(1,11):
        data=(folder/'RESTARTS'/f'rng_state{i}').read_bytes()
        assert len(data)==5000
        out.append(data[:4996])
    return out


def compare(name,seed):
    work=root/name
    work.mkdir()
    for file in ('A.mol','B.mol','parms.inp'):
        assert (raw/name/file).read_bytes()==(ref/name/file).read_bytes()
        shutil.copy(raw/name/file,work)
    for tag,opts in [('full',['-s',seed]),('first',['-s',seed,'--until','4']),
                     ('last',['-r','first/restart.rsdat'])]:
        with (work/(tag+'.log')).open('w') as f:
            subprocess.run([exe,'-f','parms.inp',*opts,'--out',tag],cwd=work,check=True,
                           timeout=30,stdout=f,stderr=f)
    full,first,last=[work/tag for tag in ('full','first','last')]
    end=(full/'restart.rsdat').read_bytes()
    assert end==(last/'restart.rsdat').read_bytes()
    for file in (cn,obs):
        assert read(full,file)==read(first,file)+read(last,file)[2:]
    def equal(a,b):
        return 'same' if a==b else 'diff'
    stream=streams(full)
    def comparison(other):
        return [equal(read(full,obs),read(other/'DATA',obs)),equal(read(full,cn),read(other/'DATA',cn)),
                equal((full/'final_coords.xyz').read_bytes(),(other/'DATA/final_coords.xyz').read_bytes()),
                equal(stream,streams(other))]
    old=comparison(raw/name)
    fixed=comparison(ref/name)
    return [name,seed,10,'same' if old==['same']*4 else 'diff',*fixed,*old,
            (first/'restart.rsdat').read_text().split()[1],end.split()[1].decode(),
            hashlib.sha256(end).hexdigest()]


with (ref/'reference.tsv').open() as f, Path('population.tsv').open('w') as out:
    writer=csv.writer(out,delimiter='\t',lineterminator='\n')
    writer.writerow('case seed end original labels counts xyz rng orig_labels orig_counts orig_xyz orig_rng first last restart_sha256'.split())
    cases=[]
    for row in csv.DictReader(f,delimiter='\t'):
        assert row['exit']=='0'
        record=compare(row['case'],row['seed'])
        cases.append(record)
        writer.writerow(record)
        out.flush()
    assert len(cases)==128
if mode=='check':
    for row in cases:
        assert row[4:8]==['same']*4,row
        assert (row[3]=='diff')==row[0].startswith(('birthP-','lossU-','lossP-')),row
        assert set(row[12:14])<={'36','37'},row
