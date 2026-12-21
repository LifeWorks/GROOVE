"""Test observed state labels together with independent population edits."""
import csv
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys

exe, src, adj, mode, exchange=sys.argv[1:]
assert exchange in ("0", "1")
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


def equal(a,b):
    return 'same' if a==b else 'diff'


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



def exchange_case(name, seed, split):
    work=root/name
    full=work/'full'
    export=work/'export'
    if split==1:
        with (work/'export.log').open('w') as f:
            subprocess.run([exe,'-f','parms.inp','-s',seed,'--export-cpp','--out','export'],
                           cwd=work,timeout=30,stdout=f,stderr=f,check=True)
        assert (full/'restart.rsdat').read_bytes()==(export/'restart.rsdat').read_bytes()
    counts=read(full,cn)
    labels=read(full,obs)
    future=labels[-(10-split):]
    end=(full/'restart.rsdat').read_bytes()
    def rng(path):
        data=(path/'RESTARTS/rng_state10').read_bytes()
        assert len(data)==5000
        return data[:4996]
    def run(cwd,log,command):
        with (cwd/(log+'.log')).open('w') as f:
            return subprocess.run(command,cwd=cwd,timeout=30,stdout=f,stderr=f).returncode
    result=[name,split]
    for tag,folder in [('reload',export),('incoming',ref/name),('original',raw/name)]:
        src=folder/'RESTARTS'
        out=work/f'{tag}-{split}'
        code=run(work,out.name,[exe,'-f','parms.inp','--import-cpp',src/f'restart{split}.dat',
                              '--cpp-rng',src/f'rng_state{split}','--out',out])
        result.append(code)
        result.extend(['-']*4 if code else [
            equal(read(out,obs),[labels[0],*labels[-(11-split):]]),
            equal(read(out,cn),[counts[0],*counts[split+1:]]),
            equal(rng(out),rng(full)),equal((out/'restart.rsdat').read_bytes(),end)])
    peers=[]
    for tag,folder in [('peer',export),('self',ref/name)]:
        src=folder/'RESTARTS'
        out=work/f'{tag}-{split}'
        out.mkdir()
        shutil.copy(src/f'restart{split}.dat',out/'restart.dat')
        shutil.copy(src/f'rng_state{split}',out/'rng_state')
        code=run(out,'back',[ref/'cpp','-r','restart.dat','-s',seed])
        result.append(code)
        if code:
            result.extend(['-']*3)
            continue
        with (out/'DATA'/obs).open() as f:
            back=list(csv.reader(f))
        result.extend([equal(back in (future,future+[future[-1]]),True),
                       equal(read(out/'DATA',cn),[counts[0],*counts[split+1:]]),
                       equal(rng(out),rng(full))])
        peers.append(out)
    if len(peers)==2:
        for file in [obs,cn,'trajectory.xyz','final_coords.xyz']:
            result.append(equal(*[(f/'DATA'/file).read_bytes() for f in peers]))
        result.append(equal(*[rng(f) for f in peers]))
    else:
        result.extend(['-']*5)
    return result


if exchange=='1':
    rows=[]
    with Path('exchange.tsv').open('w') as out:
        writer=csv.writer(out,delimiter='\t',lineterminator='\n')
        imports=[f'{name}_{key}' for name in ('reload','incoming','original')
                 for key in ('rc','labels','counts','rng','state')]
        peers=[f'{name}_{key}' for name in ('peer','self') for key in ('rc','labels','counts','rng')]
        writer.writerow(['case','split',*imports,*peers,'same_labels','same_counts',
                         'same_trajectory','same_final','same_rng'])
        for case in cases:
            for split in (1,4,9):
                row=exchange_case(*case[:2],split)
                writer.writerow(row)
                rows.append(row)
                out.flush()
    assert len(rows)==384
    if mode=='check':
        for row in rows:
            assert row[2:7]==[0]+['same']*4,row
            assert row[7:11]==[0]+['same']*3,row
            assert row[17:25]==([0]+['same']*3)*2,row
            assert row[25:]==['same']*5,row
            if row[0].split('-')[0] not in ('birthP','lossU','lossP'):
                assert row[12:17]==row[7:12],row
