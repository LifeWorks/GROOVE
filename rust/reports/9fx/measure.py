"""Reconstruct destination counters from crossing time, including text restarts."""
import csv
from hashlib import sha256
import io
from pathlib import Path
import re
import sys

code='f3d8a7118b8f4bdcbf6131eb89fa2fe44da64f35'
tests='d4312a2eb346f1fa0e62530dd1acbd0d2aa60c57'
jobs={318207:('distinct','pair',2),318208:('shared','reverse',3),318209:('overlap','pair',1),
      318213:('distinct','reverse',4),318214:('shared','pair',1),318215:('overlap','reverse',3)}
keys='direction case gap seed'.split()
base='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
diagnostic='b0c01c3100266d825c3c7e7056d7bd831bd098af8bf3d69aa553522950d4d619'


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def rows(p):
    with p.open() as f:
        return list(csv.reader(f))


def completed(root,n,rev=code,status=0):
    job=root/f'{n}.bcm11'
    log=(job/'job.log').read_text()
    assert log.startswith('Testing '+rev+'\n') and log.endswith(f'exit={status}\n')
    if rev==tests:
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))=={318211:715,318212:617}[n]
    else:
        assert digest(job/'cpp')==(base if n==318210 else diagnostic)
    return job


def check_text(p,labels,expected):
    raw=p.read_bytes().split(b'#Observables')[1].split(b'#counterArrays')[0]
    length,*pairs=raw.decode().strip().splitlines()
    assert int(length)==len(labels)
    assert [r.split() for r in pairs]==[[k,str(x)] for k,x in zip(labels,expected)]


def measure(root):
    yield ['job','scheme','order','cut',*keys,'cross','at_cut','final','ordinary','series_sha256','native_sha256']
    for n in (318211,318212):
        completed(root,n,tests)
    reference=completed(root,318210,status=1)
    old=read(reference/'compartment_switch.tsv')
    assert len(old)==32
    for n,(scheme,order,cut) in jobs.items():
        job=completed(root,n)
        for r,o in zip(read(job/'compartment_switch.tsv'),old):
            k=[r[x] for x in keys]
            assert [o[x] for x in keys]==k
            assert r['result']=='ok' and r['cpp_states']==r['rust_states']
            assert all(r[x]=='-' for x in ('counts_diff','xyz_diff','rng_diff'))
            assert all(r[x]=='1' for x in ('native','from_cpp','to_cpp','rs_obs','cpp_obs','native_obs','import_obs','return_obs'))
            name='-'.join(k)
            path=job/name
            cross=99 if r['cross']=='-' else int(r['cross'])
            if cross==99:
                assert o['result']=='ok'
            else:
                assert o['result']=='cpp-failed' and r['rust_states']=='1010'
                assert 'Error, state is invalid.' in (reference/name/'cpp.log').read_text()
            names={'distinct':['leg','one','two'],'shared':['leg','total'],'overlap':['leg']}[scheme]
            def expected(t):
                x,y=int(t>cross),int(t>cross+1)
                return {'distinct':[0,x,y],'shared':[0,x+y],'overlap':[x+y]}[scheme]
            samples=rows(path/'rs/copy_numbers_time.dat')[1:]
            assert len(samples)==11
            head=['Time (s)',*names]
            values=[[v[0],*map(str,expected(t))] for t,v in enumerate(samples)]
            for d in ['rs','DATA','native','import','back/DATA']:
                actual=rows(path/d/'observables_time.dat')
                word=[head,*values[int(len(names)>1):]]
                if d in ('native','import'):
                    word=[head,*values[cut:]]
                if d=='back/DATA':
                    word=values[cut+1:]
                assert actual==word or actual==word+[word[-1]],path/d
            for file in ['split/restart.dat',f'RESTARTS/restart{cut}.dat']:
                check_text(path/file,names,expected(cut))
            check_text(path/'back/DATA/restart.dat',names,expected(10))
            for d,t in [('split',cut),('rs',10),('native',10),('import',10)]:
                checkpoint=(path/d/'restart.rsdat').read_text().splitlines()
                assert checkpoint[0].startswith('NERDSS-RS 44 ') and checkpoint[1].split()[1]=='17'
                counts=expected(t)[int(len(names)>1):]
                assert list(map(int,checkpoint[-len(counts):]))==counts
            final=digest(path/'rs/restart.rsdat')
            assert digest(path/'native/restart.rsdat')==final
            yield [n,scheme,order,cut,*k,r['cross'],sum(expected(cut)),sum(expected(10)),
                   o['result'],digest(path/'rs/observables_time.dat'),final]


def encode(rows):
    out=io.StringIO()
    csv.writer(out,delimiter='\t',lineterminator='\n').writerows(rows)
    return out.getvalue()


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    (Path(sys.argv[2])/'counts.tsv').write_text(encode(measure(Path(sys.argv[1]))))
