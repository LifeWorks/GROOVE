"""Check flat edits using existing reference inputs and completed C++ histories."""
import csv
from hashlib import sha256
import io
from pathlib import Path
import subprocess

from point_inputs import prepare
from site_switch import cpp, root, rust


def sha(path):
    return sha256(path.read_bytes()).hexdigest()


def read(name):
    with Path(f'rust/reports/9fp/{name}.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def stock(path):
    values=[]
    for part in ('DATA','RESTARTS','back/DATA','back/RESTARTS'):
        for p in (path/part).rglob('*'):
            if not p.is_file():
                continue
            data=p.read_bytes()
            if p.name.startswith('rng_state'):
                assert len(data)==5000
                data=data[:4996]
            values.append((str(p.relative_to(path)),sha256(data).hexdigest()))
    assert len(values)==59
    text=io.StringIO()
    csv.writer(text,delimiter='\t',lineterminator='\n').writerows(sorted(values))
    return sha256(text.getvalue().encode()).hexdigest()


def trial(row, moderate, prefix):
    case,seed,order=key=(row['case'],row['seed'],row['order'])
    name='-'.join(key)
    job=root.parent/(row['job']+'.bcm11')
    assert sha(job/'cpp')==sha(cpp)
    prior=job/name
    folder=root/(('matched-' if moderate else 'original-')+name)
    edits=prepare(folder,case,order,constraint='flat')
    if moderate:
        assert (job/'job.log').read_text().endswith('exit=0\n')
        assert stock(prior)==row['all_sha256']
        for file in (['model.inp','rates.inp'] if case=='release' else [])+['cd.inp']:
            p=folder/file
            old="onRate3Dka = "+("1e6" if file=="cd.inp" else "1e7")
            text=p.read_text()
            assert text.count(old)==1
            p.write_text(text.replace(old,"onRate3Dka = 988.19"))
    else:
        assert 'TimeoutExpired' in (job/'job.log').read_text()
    for file in ['contact.txt','model.inp','A.mol','R.mol','C.mol','D.mol',*edits]:
        assert sha(folder/file)==sha(prior/file),file

    def invoke(out, args):
        with (folder/(out+'.log')).open('w') as f:
            subprocess.run([rust,*args,'--out',out],stdout=f,stderr=f,cwd=folder,check=True,timeout=45)

    base=['-f','model.inp','--serial-neighbors']
    invoke('original',base+['-s',seed,'-c','contact.txt','--until','1'])
    initial=['-r','original/restart.rsdat']
    current=initial
    hashes=[]
    for i,edit in enumerate(edits):
        base+=['-a',edit]
        stage=f'edit{i}'
        invoke(stage,base+current+['--until','1'])
        current=['-r',stage+'/restart.rsdat']
        hashes.append(sha(folder/current[-1]))
    assert len(set(hashes))==4
    invoke('rs',base+initial)
    invoke('staged',base+current)
    invoke('split',base+initial+['--until','3','--export-cpp'])
    invoke('resume',base+['-r','split/restart.rsdat'])
    invoke('readback',base+['--import-cpp','split/restart.dat','--cpp-rng','split/rng_state'])
    full=folder/'rs'
    actual=sha(full/'restart.rsdat')
    assert all(sha(folder/b/'restart.rsdat')==actual for b in ('staged','resume'))
    for f in ('copy_numbers_time.dat','rng_state','final_coords.xyz'):
        assert sha(folder/'resume'/f)==sha(folder/'readback'/f)
    with (full/'copy_numbers_time.dat').open() as f:
        header,*data=csv.reader(f)
    assert len(data)==10
    for line in data:
        a,r,c,d,ar,cd=map(int,line[1:])
        assert a+ar==r+ar==1 and c+cd==d+cd==12
    imported,returned='na','na'
    if moderate or case=='history':
        first=prior/'RESTARTS'
        invoke('imported',base+['--import-cpp',first/'restart1.dat','--cpp-rng',first/'rng_state1'])
        for f in ('copy_numbers_time.dat','rng_state','final_coords.xyz'):
            assert sha(folder/'imported'/f)==sha(full/f)
        imported='1'
    if moderate:
        peer=prior/'back'
        assert prefix['job']==row['job']
        for f in ('restart.dat','rng_state'):
            assert sha(folder/'split'/f)==sha(peer/f), (name,f)
        with (peer/'DATA/copy_numbers_time.dat').open() as f:
            _,*back=csv.reader(f)
        if len(back)==9:
            assert back[-1]==back[-2]
            back.pop()
        # Both files include their own initial frame. Match the return
        # beginning at the split, including the counts at step three.
        assert len(back)==8
        assert [float(r[0]) for r in back]==[float(r[0]) for r in data[-len(back):]]
        assert [r[1:] for r in back]==[r[1:] for r in data[-len(back):]]
        assert sha(peer/'DATA/final_coords.xyz')==sha(full/'final_coords.xyz')
        for step in range(4,11):
            p=f'RESTARTS/rng_state{step}'
            assert (full/p).read_bytes()[:4996]==(peer/p).read_bytes()[:4996]
        returned='1'
    combined=sha256(''.join(hashes).encode()).hexdigest()
    expected=(prefix['final'] if moderate else row['final_sha256'])
    before=''.join(prefix[f'edit{i}'] for i in range(4))
    edits_match=(combined==(sha256(before.encode()).hexdigest() if moderate else row['edits_sha256']))
    return ['matched' if moderate else 'original',*key,row['job'],1,1,imported,returned,
            int(edits_match),int(actual==expected),combined,actual,sha(full/'final_coords.xyz'),sha(full/'rng_state')]


if __name__=='__main__':
    assert __debug__
    with (root/'plane_replay.tsv').open('w') as output:
        writer=csv.writer(output,delimiter='\t',lineterminator='\n')
        writer.writerow('group case seed order control native readback imported returned prior_edits prior_final edits final xyz rng'.split())
        for moderate in (False,True):
            rows=read('comparison' if moderate else 'timeouts')
            prefixes=read('prefixes')
            assert len(rows)==len(prefixes)==16
            for r,p in zip(rows,prefixes):
                assert all(r[k]==p[k] for k in ('case','seed','order'))
                values=trial(r,moderate,p)
                print(*values[:11])
                writer.writerow(values)
                output.flush()
