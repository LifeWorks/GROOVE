"""Reconstruct the first projected retry and compare all serial prefixes."""
from pathlib import Path
import csv
import hashlib
import io
import math
import runpy
import sys

here = Path(__file__).resolve().parent
prefix = runpy.run_path(str(here.parent/'9fm/measure.py'))
orders = prefix['orders']


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def xyz(folder):
    data=(folder/'trajectory.xyz').read_text().splitlines()
    poses={}
    for i in range(0,len(data),54):
        assert data[i]=='52'
        step=int(data[i+1].split()[-1])
        row=[tuple(map(float,r.split()[-3:])) for r in data[i+2:i+54:2]]
        assert len(row)==26 and poses.setdefault(step,row)==row
    return poses


def cursor(path,t):
    return int.from_bytes((path/f'RESTARTS/rng_state{t}').read_bytes()[4992:4996],'little')


def projection(root):
    yield 'order step changed_ids old_cursor cpp_cursor fixed_cursor old_xy old_distance cpp_xy cpp_distance'.split()
    for order in orders:
        name=f'history-2-{order}'
        before=root/'318017.bcm11'/name
        after=root/'318029.bcm11'/name
        old=xyz(before/'rs')
        cpp=xyz(before/'back/DATA')
        new=xyz(after/'rs')
        assert cpp==xyz(after/'back/DATA')
        assert all(new[t]==cpp[t] for t in cpp)
        assert all(old[t]==new[t] for t in range(1,5))
        for t in range(4,11):
            ids=[str(i) for i,(a,b) in enumerate(zip(old[t],cpp[t])) if a!=b]
            values=[cursor(path,t) for path in (before/'rs',before/'back',after/'rs')]
            for poses in (old,cpp):
                a,b=poses[t][3],poses[t][16]
                values.extend([math.dist(a[:2],b[:2]),math.dist(a,b)])
            if t==5:
                assert abs(math.dist(new[t][6],new[t][16])-2)<2e-6
            yield [order,t,','.join(ids) or '-',*values]


def serial(root,targets):
    yield 'job case seed order initial edited comparisons edit0 edit1 edit2 edit3 final xyz rng'.split()
    for n in targets:
        job=root/f'{n}.bcm11'
        assert (job/'job.log').read_text().endswith('exit=0\n')
        for r in read(job/'point_add.tsv'):
            case,seed,order=r['case'],r['seed'],r['order']
            path=job/f'{case}-{seed}-{order}'
            yield [n,case,seed,order,*prefix['replay'](path,order,1,math.inf)]


def encode(rows):
    buf=io.StringIO()
    csv.writer(buf,delimiter='\t',lineterminator='\n').writerows(rows)
    return buf.getvalue()


def tables(root):
    return {'projection':encode(projection(root)), 'prefixes':encode(serial(root,[318029]))}


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    for key,table in tables(Path(sys.argv[1])).items():
        (Path(sys.argv[2])/(key+'.tsv')).write_text(table)
