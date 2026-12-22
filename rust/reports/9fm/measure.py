"""Recheck serial prefixes and both exchange directions from original outputs."""
import csv
import hashlib
import itertools
import math
from pathlib import Path
import sys

jobs = [('point_add',317965,('history','release')),('dynamic_add',317966,('parent','bound_parent'))]
seeds = (1,2,7,123)
orders = ('rate-first','add-first')
driver = '00a83c01e0a96d08c0458f0aa78510a39983dba4'
reference = 'c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def checkpoint(folder):
    data = (folder/'restart.rsdat').read_bytes()
    _,info,mt,*particles = data.splitlines()
    # A draw can advance only the cursor within one MT19937 block.
    _,step,size,cursor,*_ = map(int,info.split())
    return step,(cursor,mt),particles[:size],digest(data)


def counts(path):
    with (path/'copy_numbers_time.dat').open() as f:
        return [tuple(map(int,row[1:])) for row in list(csv.reader(f))[1:]]


def replay(folder, order, parent, radius):
    step,mt,before,_ = checkpoint(folder/'original')
    assert step==parent
    initial = len(before)
    sequence = [0,12,12,0] if order=='rate-first' else [12,12,0,0]
    hashes = []
    for i,delta in enumerate(sequence):
        step,rng,particles,sha = checkpoint(folder/f'edit{i}')
        assert step==parent and len(particles)==len(before)+delta
        assert particles[:len(before)]==before
        assert (mt==rng)==(delta==0)
        hashes.append(sha)
        mt,before = rng,particles
    assert len(set(hashes))==4
    for row in before:
        assert math.hypot(*map(float,row.split()[2:5]))<=radius+1e-12
    rs = folder/'rs'
    last,_,_,native = checkpoint(rs)
    assert last==10
    assert native==checkpoint(folder/'staged')[3]==checkpoint(folder/'resume')[3]
    xyz = (rs/'final_coords.xyz').read_bytes()
    full = counts(rs)
    states = []
    for peer,peer_rng,start in [(folder/'from_cpp',folder/'from_cpp',parent),
                                (folder/'back/DATA',folder/'back',parent+2)]:
        assert xyz==(peer/'final_coords.xyz').read_bytes()
        other = counts(peer)
        suffix = full[start-parent:]
        assert other==suffix or other==suffix+[suffix[-1]]
        for t in range(start+1,11):
            f = Path('RESTARTS')/f'rng_state{t}'
            rng = (rs/f).read_bytes()[:4996]
            assert len(rng)==4996 and rng==(peer_rng/f).read_bytes()[:4996]
            states.append(rng)
    return [initial,len(before),len(states),*hashes,native,digest(xyz),digest(b''.join(states))]


def measure(root):
    yield 'job case seed order initial edited comparisons edit0 edit1 edit2 edit3 final xyz rng'.split()
    for suite,n,cases in jobs:
        job = root/f'{n}.bcm11'
        log = (job/'job.log').read_text()
        assert log.startswith('Testing '+driver+'\n') and log.endswith('exit=0\n')
        assert digest((job/'sphere').read_bytes())==reference
        parent,radius = (3,806) if suite=='dynamic_add' else (1,16)
        for case,seed,order in itertools.product(cases,seeds,orders):
            path = job/f'{case}-{seed}-{order}'
            yield [n,case,seed,order,*replay(path,order,parent,radius)]


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    with (Path(sys.argv[2])/'prefixes.tsv').open('w') as f:
        csv.writer(f,delimiter='\t',lineterminator='\n').writerows(measure(Path(sys.argv[1])))
