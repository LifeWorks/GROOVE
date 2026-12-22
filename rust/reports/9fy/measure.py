"""Recompute whole-body counters independently from species and monotone IDs."""
import csv
from hashlib import sha256
import io
from pathlib import Path
import re
import sys

revision='c1e7c116cabf442a6f6c03a1f16d67cb9992ec5a'
schemes={318221:'distinct',318222:'shared',318223:'overlap',318224:'all',318225:'distinct'}
keys='sites mode seed rate'.split()


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def data(p):
    if not p.is_file():
        return []
    with p.open() as f:
        return list(csv.reader(f))


def completed(root,n):
    job=root/f'{n}.bcm11'
    log=(job/'job.log').read_text()
    assert log.startswith('Testing '+revision+'\n') and log.endswith('exit=0\n'),n
    if n in (318227,318229):
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))=={318227:716,318229:618}[n]
    else:
        original=root/('317428.bcm11' if n==318225 else '317429.bcm11')
        for name in ('cpp','wide_population.tsv'):
            assert digest(job/name)==digest(original/name),job/name
    return job


def allocations(path,t):
    if t==0:
        return 2
    part='rs' if t==10 else f'{t}/split' if t in (1,3) else f'sample{t}'
    report=(path/part/'restart.rsdat').read_text().splitlines()
    assert report[0].startswith('NERDSS-RS 44 ')
    _,version,step,n,_,end,*_=map(int,report[1].split())
    assert version==24 and step==t
    ids=[int(s.split()[0]) for s in report[3:3+n]]
    assert sorted(set(ids))==ids and all(0<=x<end for x in ids)
    return end


def expected(path,r,style):
    mode=r['mode']
    _,*samples=data(path/'rs/copy_numbers_time.dat')
    assert len(samples)==11
    names=['net']
    if style=='distinct':
        names=(['added'] if mode!='loss' else [])+['changed']+(['lost'] if mode in ('both','loss') else [])
    changes=[]
    series=[]
    for t,sample in enumerate(samples):
        raw=list(map(int,sample[1:]))
        bonds=raw[-1]
        n=sum(raw[:2])+bonds
        births=(allocations(path,t)-2 if mode=='both' else 0 if mode=='loss' else n-2)
        deaths=births+2-n
        activated=raw[-2]-(births if mode in ('birthP','both') else 0)
        row=(births,deaths,activated)
        assert all(x>=0 for x in row)
        assert not changes or all(x>=a for x,a in zip(row,changes[-1]))
        changes.append(row)
        net=n if style=='shared' else n-2+bonds+activated*int(style=='all')
        values={'net':net,'added':2+births,'lost':2-deaths,'changed':activated}
        series.append([sample[0],*[str(values[k]) for k in names]])
    assert (births,deaths)==(int(r['births']),int(r['deaths']))
    assert int(r['final'])==n
    return names,series,changes[-1]


def serial(path,names,values):
    chunk=path.read_bytes().split(b'#Observables')[1].split(b'#counterArrays')[0]
    length,*pairs=chunk.decode().strip().splitlines()
    assert int(length)==len(names)
    return [v.split() for v in pairs]==[[k,x] for k,x in zip(names,values[1:])]


def equal(folder,rows):
    found=data(folder/'observables_time.dat')
    return int(found==rows or found==rows+[rows[-1]])


def measure(root):
    reference=completed(root,318226)
    yield ['job','scheme',*keys,'births','deaths','changes','min','max','ordinary_or_diagnostic',
           'text1','import1','return1','text3','import3','return3','series_sha256','restart_sha256']
    for n,style in schemes.items():
        job=completed(root,n)
        for r in read(job/'wide_population.tsv'):
            key=[r[k] for k in keys]
            name='-'.join(key)
            path=job/name
            direct=path/'rs'
            for file in ('trajectory.xyz','copy_numbers_time.dat','final_coords.xyz','rng_state'):
                assert digest(direct/file)==digest(reference/name/'rs'/file),(path,file)
            names,rows,changes=expected(path,r,style)
            header=['Time (s)',*names]
            # The serial header includes a single literal zero at step
            # zero. The stored counter already includes initial copies.
            initial=([['0','0']] if len(names)==1 else [])+rows[1:]
            assert data(direct/'observables_time.dat')==[header,*initial],path
            values=[int(x) for row in initial for x in row[1:]]
            fresh=equal(path/'DATA',[header,*initial])
            checkpoints=[]
            for step in (1,3):
                folder=path/str(step)
                assert digest(folder/'native/restart.rsdat')==digest(direct/'restart.rsdat')
                assert serial(folder/'split/restart.dat',names,rows[step])
                text=serial(path/f'RESTARTS/restart{step}.dat',names,rows[step])
                for peer in ('native','reimport'):
                    assert equal(folder/peer,[header,*rows[step:]]),folder/peer
                status=r[f'from_cpp{step}']
                imported='RX1' if status=='RX1' else equal(folder/'import',[header,*rows[step:]])
                returned=equal(folder/'back/DATA',rows[step+1:])
                if status=='1':
                    assert imported,(n,folder)
                if r[f'to_cpp{step}']=='1':
                    assert returned,(n,folder)
                checkpoints.extend([int(text),imported,returned])
            yield [n,style,*key,*changes,min(values),max(values),fresh,*checkpoints,
                   digest(direct/'observables_time.dat'),digest(direct/'restart.rsdat')]
        print(n,style,'checked',flush=True)
    for n in [318227,318229]:
        completed(root,n)


def encode(rows):
    out=io.StringIO()
    csv.writer(out,delimiter='\t',lineterminator='\n').writerows(rows)
    return out.getvalue()


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    (Path(sys.argv[2])/'counts.tsv').write_text(encode(measure(Path(sys.argv[1]))))
