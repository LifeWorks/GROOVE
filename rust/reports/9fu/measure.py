"""Reconstruct the switch and live bond contributions independently for all cases."""
import csv
from hashlib import sha256
from itertools import product
import io
from pathlib import Path
import sys

version="d916b61c41ce4f525a70ac55c4306a0f9e7e1374"
reference="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
jobs={318175:(1,1,0),318176:(0,3,1),318179:(0,1,0),318180:(1,3,1),
      318181:(1,3,0),318182:(0,1,1),318183:(0,3,0),318184:(1,1,1)}
keys='scheme site rate order mode'.split()
dimensions=[('single','distinct','shared','bond'),'cq',('0','1e6','1e10'),
            ('forward','reverse'),('free','catalytic')]


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def csv_data(path):
    with path.open() as f:
        return list(csv.reader(f))


def baseline(r,early,returning):
    return 2*int(returning and r['scheme']!='bond' and (early or r['scheme']!='shared'))


def columns(scheme):
    return {'single':['changed'],'shared':['changed'],'distinct':['bound','changed'],'bond':['bound']}[scheme]


def values(r,floor,switches,bonds):
    return [bonds if k=='bound' else floor+switches+(bonds if r['scheme']=='shared' else 0)
            for k in columns(r['scheme'])]


def saved(path):
    part=path.read_text().split('#Observables')[1].split('#counterArrays')[0].strip().splitlines()
    assert int(part[0])==len(part)-1
    return {k:int(v) for k,v in (line.split() for line in part[1:])}


def inspect(d,r,early,step,returning):
    labels,*counts=csv_data(d/'rs/copy_numbers_time.dat')
    assert len(counts)==11
    assert [labels,*counts]==csv_data(d/'DATA/copy_numbers_time.dat')[:12]
    assert digest(d/'rs/restart.rsdat')==digest(d/'native/restart.rsdat')
    layout=5 if r['scheme']=='bond' else 44
    assert (d/'split/restart.rsdat').read_text().startswith(f'NERDSS-RS {layout} ')
    index=labels.index(f"A({r['site']}~{'U' if returning else 'P'})")
    floor=baseline(r,early,returning)
    target=[int(row[index]) for row in counts]
    bonds=[int(row[-1]) for row in counts]
    assert target==sorted(target) and target[0]==0 and max(target)<=2
    assert set(bonds)<={0,1}
    names=columns(r['scheme'])
    rows=[]
    for t,line in enumerate(counts):
        if t==0 and len(names)>1:
            continue
        obs=values(r,floor,target[t],bonds[t]) if t else [0]
        rows.append([line[0],*map(str,obs)])
    header=['Time (s)',*names]
    shift=int(len(names)>1)
    for case in ('rs','DATA','native','import','back/DATA'):
        observed=csv_data(d/case/'observables_time.dat')
        if case=='back/DATA':
            expected=rows[step+1-shift:]
        else:
            expected=[header,*rows[step-shift if case in ('native','import') else 0:]]
        assert observed==expected or observed==expected+[expected[-1]],(d,case)
    for path in [d/f'RESTARTS/restart{step}.dat',d/'split/restart.dat']:
        assert saved(path)==dict(zip(names,values(r,floor,target[step],bonds[step])))
    for t in range(1,11):
        name=f'RESTARTS/rng_state{t}'
        expected=(d/'rs'/name).read_bytes()[:4996]
        assert len(expected)==4996
        for side in (['.'] if t<=step else ['.','native','import','back']):
            assert expected==(d/side/name).read_bytes()[:4996]
    return [floor,layout,''.join(map(str,target)),''.join(map(str,bonds)),digest(d/'rs/observables_time.dat')]


def measure(root):
    yield ['job','early','step','returning',*keys,'floor','layout','switches','bonds','observations_sha256']
    for n,params in jobs.items():
        d=root/f'{n}.bcm11'
        log=(d/'job.log').read_text()
        assert log.startswith('Testing '+version+'\n') and log.endswith('exit=0\n'), n
        assert digest(d/'cpp')==reference
        rows=read(d/'assembly_observables.tsv')
        assert len(rows)==96
        for r,key in zip(rows,product(*dimensions)):
            assert tuple(r[k] for k in keys)==key
            assert r['result']=='same'
            path=d/'-'.join(key)
            yield [n,*params,*key,*inspect(path,r,*params)]


def encode(rows):
    buf=io.StringIO()
    csv.writer(buf,delimiter='\t',lineterminator='\n').writerows(rows)
    return buf.getvalue()


if __name__=='__main__':
    (Path(sys.argv[2])/'counts.tsv').write_text(encode(measure(Path(sys.argv[1]))))
