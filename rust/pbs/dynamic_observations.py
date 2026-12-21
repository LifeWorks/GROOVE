"""Compare independent serial producers and dynamic point checkpoints."""
import csv
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys

exe, source, fixed, mode = sys.argv[1:]
root = Path.cwd()
raw, ref = Path(source), Path(fixed)
coupled = raw==ref
imports = ('reload','incoming') if coupled else ('reload','incoming','original')
obs, cn = 'observables_time.dat', 'copy_numbers_time.dat'
rst = 'restart.rsdat'
assert mode in ('check','probe') and __debug__


def table(folder,name):
    with (folder/name).open() as f:
        return list(csv.reader(f))


def fresh(folder,name):
    rows=table(folder/'DATA',name)
    assert rows[-1]==rows[-2]
    return rows[:-1]


def run(folder,log,cmd):
    with (folder/(log+'.log')).open('w') as f:
        return subprocess.run(cmd, cwd=folder, timeout=30, stdout=f, stderr=f).returncode


def equal(a,b):
    return 'same' if a==b else 'diff'


def stream(folder,i):
    data=(folder/'RESTARTS'/f'rng_state{i}').read_bytes()
    assert len(data)==5000
    return data[:4996]


def compare(row):
    name, seed = row['case'],row['seed']
    stock, src, work = raw/name, ref/name, root/name
    work.mkdir()
    files = ['B.mol'] if coupled else ['R.mol','C.mol']
    for file in ('parms.inp','initial.txt','A.mol',*files):
        assert (stock/file).read_bytes()==(src/file).read_bytes()
        shutil.copy(src/file,work)
    rust=[exe,'-f','parms.inp']
    initial=['-c','initial.txt','-s',seed]
    for tag,opts in [('full',initial),('export',initial+['--export-cpp']),
                     ('first',initial+['--until','4']),('last',['-r','first/restart.rsdat'])]:
        assert run(work,tag,[*rust,*opts,'--out',tag])==0, (name,tag)
    full,export,first,last=[work/tag for tag in ('full','export','first','last')]
    state=(full/rst).read_bytes()
    assert state.startswith(b'NERDSS-RS 38 ') and state==(last/rst).read_bytes()==(export/rst).read_bytes()
    for file in (obs,cn):
        assert table(full,file)==table(first,file)+table(last,file)[2:]
    counts=fresh(src,cn)
    labels=fresh(src,obs)
    original=fresh(stock,obs)
    assert counts==fresh(stock,cn)
    assert (src/'DATA/final_coords.xyz').read_bytes()==(stock/'DATA/final_coords.xyz').read_bytes()
    assert (original!=labels)==(row['name']=='bound' and row['style']!='shared')
    rng=[stream(src,i) for i in range(1,11)]
    assert rng==[stream(stock,i) for i in range(1,11)]
    details=[name,seed,10,equal(table(full,obs),original),
             equal(table(full,obs),labels),equal(table(full,cn),counts),
             equal((full/'final_coords.xyz').read_bytes(),(src/'DATA/final_coords.xyz').read_bytes()),
             equal([stream(export,i) for i in range(1,11)],rng),
             hashlib.sha256(state).hexdigest()]
    population.writerow(details)
    cases.append(details)
    for split in (1,4,9):
        results=[name,split]
        for tag, folder in zip(imports,(export,src,stock)):
            output=f'{tag}-{split}'
            source=folder/'RESTARTS'
            code=run(work,output,[*rust,'--import-cpp',source/f'restart{split}.dat',
                                  '--cpp-rng',source/f'rng_state{split}','--out',output])
            entry=[code,'-','-','-','-']
            if not code:
                data=work/output
                entry[1:]=[equal(table(data,obs),[labels[0],*labels[-(11-split):]]),
                           equal(table(data,cn),[counts[0],*counts[split+1:]]),
                           equal(stream(data,10),stream(export,10)),
                           equal((data/rst).read_bytes(),state)]
            results.extend(entry)
        reference=export/'RESTARTS'
        peer=work/f'peer-{split}'
        peer.mkdir()
        shutil.copy(reference/f'restart{split}.dat',peer/'restart.dat')
        shutil.copy(reference/f'rng_state{split}',peer/'rng_state')
        code=run(peer,'back',[ref/'peer','-r','restart.dat','-s',seed])
        entry=[code,'-','-','-']
        if not code:
            back=table(peer/'DATA',obs)
            expected=labels[-(10-split):]
            entry[1:]=[equal(back in (expected,expected+[expected[-1]]),True),
                       equal(fresh(peer,cn),[counts[0],*counts[split+1:]]),
                       equal(stream(peer,10),stream(export,10))]
        results.extend(entry)
        exchange.writerow(results)
        splits.append(results)


cases, splits = [], []
with (ref/'reference.tsv').open() as src, Path('population.tsv').open('w') as out, Path('exchange.tsv').open('w') as ex:
    population=csv.writer(out,delimiter='\t',lineterminator='\n')
    exchange=csv.writer(ex,delimiter='\t',lineterminator='\n')
    population.writerow('case seed end original labels counts xyz rng restart_sha256'.split())
    paths=[f'{tag}_{key}' for tag in (*imports,'peer')
           for key in ('rc','labels','counts','rng','state') if key!='state' or tag!='peer']
    exchange.writerow(['case','step',*paths])
    for row in csv.DictReader(src,delimiter='\t'):
        compare(row)
        out.flush()
        ex.flush()
    assert len(cases)==(120 if coupled else 96) and len(splits)==3*len(cases)
if mode=='check':
    for row in cases:
        assert row[4:8]==['same']*4,row
    for row in splits:
        assert row[2:7]==[0]+['same']*4 and row[7:11]==[0]+['same']*3,row
        if coupled:
            assert row[12:]==[0]+['same']*3,row
            continue
        if row[0].startswith(('bound-single','bound-separate')):
            assert row[12]!=0,row
        else:
            assert row[7:12]==row[12:17],row
        assert row[17:]==[0]+['same']*3,row
