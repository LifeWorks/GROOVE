"""Reconstruct turnover in a sphere and check each labelled split against the base run."""
from hashlib import sha256
import math
from pathlib import Path
import re
import runpy
import sys
from types import SimpleNamespace

here=Path(__file__).resolve().parent
b=SimpleNamespace(**runpy.run_path(str(here.parent/'9fy/measure.py')))
revision='6465d131cf84111e153cb7224f323a49d6ac934d'
driver='9db45bcaa010461e97baa0b4b4d06cfccc6d800c'
labels={318508:'distinct',318510:'plain',318511:'shared',318512:'overlap',318513:'all'}
files=('copy_numbers_time.dat','trajectory.xyz','final_coords.xyz','rng_state')


def job(root,n):
    path=root/f'{n}.bcm11'
    log=(path/'job.log').read_text().splitlines()
    assert log[0]=='Testing '+revision and log[-1]=='exit=0',n
    if n>=318508:
        assert log[1]=='Driver '+driver
        assert b.digest(path/'sphere')=='c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b'
    return path


def track(path,n):
    _,*rows=b.data(path/'copy_numbers_time.dat')
    frames=iter((path/'trajectory.xyz').read_text().splitlines())
    assert len(rows)==11
    points=0
    largest=0.
    for step,row in enumerate(rows):
        size=int(next(frames))
        assert size==(int(row[1])+int(row[2])+int(row[-1]))*(n+1)
        assert next(frames).strip()==f'iteration: {step}'
        points+=size
        for _ in range(size):
            label,x,y,z=next(frames).split()
            r=math.sqrt(sum(float(k)**2 for k in (x,y,z)))
            assert label=='A' and r<=160.000001,(path,step,r)
            largest=max(largest,r)
    assert next(frames,None) is None
    return points,largest


def histories(root):
    yield ['job','style',*b.keys,'final','births','deaths','active','bonds','frames','points',
           'furthest','native','readback','motion_sha256','obs_sha256','restart_sha256']
    seen={}
    for n,style in labels.items():
        folder=job(root,n)
        rows=b.read(folder/'wide_population.tsv')
        for r in rows:
            key=tuple(r[k] for k in b.keys)
            path=folder/'-'.join(key)
            assert 'sphereR = 160' in (path/'model.inp').read_text()
            direct=path/'rs'
            assert all(r['native'+k]=='1' for k in ('1','3'))
            assert all(r[k]=='na' for k in 'header counts_diff rng_diff xyz from_cpp1 from_cpp3 to_cpp1 to_cpp3'.split())
            motion=sha256(''.join(b.digest(direct/name) for name in files).encode()).hexdigest()
            assert seen.setdefault(key,motion)==motion,(key,style)
            points,largest=track(direct,int(key[0]))
            if style!='plain':
                names,series,_=b.expected(path,r,style)
                header=['Time (s)',*names]
                initial=([['0','0']] if len(names)==1 else [])+series[1:]
                assert b.data(direct/'observables_time.dat')==[header,*initial],(n,key)
            else:
                assert not b.data(direct/'observables_time.dat')
            for step in (1,3):
                part=path/str(step)
                assert b.digest(part/'native/restart.rsdat')==b.digest(direct/'restart.rsdat')
                if style!='plain':
                    assert b.serial(part/'split/restart.dat',names,series[step])
                    for peer in ('native','reimport'):
                        assert b.equal(part/peer,[header,*series[step:]]),(n,key,step)
                for name in ('copy_numbers_time.dat','final_coords.xyz','observables_time.dat'):
                    assert b.digest(part/'native'/name)==b.digest(part/'reimport'/name)
                for t in range(step+1,11):
                    f=f'RESTARTS/rng_state{t}'
                    assert b.digest(part/'reimport'/f)==b.digest(direct/f)
            yield [n,style,*key,*(r[k] for k in ('final','births','deaths','active','bonds')),
                   11,points,format(largest,'.10f'),2,2,motion,b.digest(direct/'observables_time.dat'),
                   b.digest(direct/'restart.rsdat')]
        print('Checked',n,style,len(rows),flush=True)


def reference(root):
    for n,tests in [(318504,721),(318505,623)]:
        log=(job(root,n)/'job.log').read_text()
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==tests
    assert b.digest(job(root,318506)/'wide_population.tsv')==b.digest(root/'318225.bcm11/wide_population.tsv')
    source=job(root,318509)
    paired=job(root,318508)
    values=b.read(source/'wide_population.tsv')
    assert len(values)==48
    pilot=b.read(root/'318503.bcm11/wide_population.tsv')
    assert len(pilot)==18 and values[:16]==pilot[:16]
    yield [*values[0],'observables','text1','text3','import_obs1','import_obs3','return_obs1','return_obs3']
    for row in values:
        key='-'.join(row[k] for k in b.keys)
        path=source/key
        for f in [*files,'observables_time.dat','restart.rsdat']:
            assert b.digest(path/'rs'/f)==b.digest(paired/key/'rs'/f)
        names,series,_=b.expected(path,row,'distinct')
        header=['Time (s)',*names]
        fresh=b.equal(path/'DATA',[header,*series[1:]])
        text=[int(b.serial(path/f'RESTARTS/restart{i}.dat',names,series[i])) for i in (1,3)]
        inc=[b.equal(path/str(i)/'import',[header,*series[i:]]) for i in (1,3)]
        out=[b.equal(path/str(i)/'back/DATA',series[i+1:]) for i in (1,3)]
        yield [*row.values(),fresh,*text,*inc,*out]


def results(root):
    return {'histories':b.encode(histories(root)),'reference':b.encode(reference(root))}


if __name__=='__main__':
    assert __debug__ and len(sys.argv)==3
    for k,t in results(Path(sys.argv[1])).items():
        (Path(sys.argv[2])/(k+'.tsv')).write_text(t)
