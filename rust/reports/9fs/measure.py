"""Reconstruct failed wall proposals and check released and resumed trajectories."""
from pathlib import Path
import csv
import hashlib
import math
import sys

versions = {
    318115: '1bc0158d475414c45a79d07641ea541e7a82845d',
    318118: '8bb69b98ee6b8f3da48c3689ee916f9a0a3e9799',
    318119: 'b2a26bd9b12befa162a98baa1639d3439ef3d680',
}
reference = 'cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
keys = ['shape','mode','start','seed']


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def frames(folder):
    lines = (folder/'trajectory.xyz').read_text().splitlines()
    n = int(lines[0])
    assert n in (4,6) and len(lines) % (n+2) == 0
    result = {}
    for i in range(0,len(lines),n+2):
        assert int(lines[i]) == n
        t = int(lines[i+1].split()[-1])
        if t in result:
            assert t==10 and i+n+2==len(lines) and result[t]==lines[i+2:i+2+n]
        result[t] = lines[i+2:i+2+n]
    return result


def wall(d,t):
    def coords(frame):
        return [tuple(map(float,s.split()[-3:])) for s in frame]
    a,b = (coords(frames(d/name)[t]) for name in ['rs','DATA'])
    width = len(a)//2
    i, = (j for j in range(0,len(a),width) if a[j]!=b[j])
    # Undo the center reflection at R=24, then recover all rotated sites.
    old = [v*(48/math.hypot(*a[i])-1) for v in a[i]]
    points = [[x+y-z for x,y,z in zip(old,site,a[i])] for site in a[i:i+width]]
    near = min(range(width),key=lambda s:math.hypot(*points[s]))
    tip = points[near]
    r = math.hypot(*tip)
    assert math.hypot(*old)+2. < 24 and near!=0 and 0<r<24
    expected = [x+2*(24/r-1)*y for x,y in zip(old,tip)]
    err = math.dist(expected,b[i])
    assert err < 4e-6
    return [t,i//width,near,format(math.hypot(*old),'.8f'),format(r,'.8f'),
            format(math.dist(a[i],b[i]),'.8f'),format(err,'.10f')]


def counts(folder):
    with (folder/'copy_numbers_time.dat').open() as stream:
        labels,*data = csv.reader(stream)
    return labels, [tuple(map(int,line[1:])) for line in data]


def verify(d,row):
    data = frames(d/'rs')
    labels,samples = counts(d/'rs')
    assert set(data)==set(range(11)) and len(samples)==11
    assert (d/'native/restart.rsdat').read_bytes()==(d/'rs/restart.rsdat').read_bytes()
    width = len(data[0])//2
    for t,frame in data.items():
        kinds = []
        for line in frame[::width]:
            label,*xyz = line.split()
            kinds.append(label)
            radius = math.hypot(*map(float,xyz))
            assert label in ['A','B']
            assert radius >= 24-2e-6 if label=='A' else radius <= 24+2e-6
        assert samples[t]==tuple(kinds.count(k) for k in 'AB' for _ in range(width-1))
    for side,begin in [('DATA',0),('native',3),('import',3),('back/DATA',3)]:
        sub = d/side
        rows = frames(sub)
        names,values = counts(sub)
        assert names==labels,(d,side,names,labels)
        if len(values)==12-begin and values[-2]==values[-1]:
            values.pop()
        assert values==samples[begin:],(d,side,values,samples[begin:])
        for t in range(begin+1 if begin else 0,11):
            assert data[t]==rows[t],(d,side,t)
        assert (sub/'final_coords.xyz').read_bytes()==(d/'rs/final_coords.xyz').read_bytes()
        states = sub.parent/'RESTARTS' if sub.name=='DATA' else sub/'RESTARTS'
        for t in range(begin+1,11):
            path = f'rng_state{t}'
            expected = (d/'rs/RESTARTS'/path).read_bytes()[:4996]
            assert len(expected)==4996 and expected==(states/path).read_bytes()[:4996],(d,side,t)
    if row['shape']=='point':
        for file in ['RESTARTS/restart3.dat','split/restart.dat']:
            body=(d/file).read_bytes().split(b'#All Complexes and their components')[1]
            assert abs(float(body.splitlines()[2].split()[2])-0.0001)<1e-9


def collect(root):
    yield keys + 'step particle site proposed nearest displacement residual'.split()
    for n,version in versions.items():
        job=root/f'{n}.bcm11'
        log=(job/'job.log').read_text()
        assert log.startswith(f'Testing {version}\n') and log.endswith(f'exit={int(n!=318119)}\n')
        assert digest(job/'cpp')==reference
        for r in read(job/'transit.tsv'):
            key=[r[k] for k in keys]
            d=job/'-'.join(key)
            if n==318115 and r['shape']=='point':
                assert 'inconsistent assembly component properties' in (d/'import.log').read_text()
            if n==318118 and r['xyz']!='-':
                yield key+wall(d,int(r['xyz']))
            if n==318119:
                verify(d,r)


if __name__=='__main__':
    with (Path(sys.argv[2])/'wall.tsv').open('w') as f:
        csv.writer(f,delimiter='\t',lineterminator='\n').writerows(collect(Path(sys.argv[1])))
