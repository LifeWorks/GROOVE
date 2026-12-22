"""Reconstruct the change in axial serial traversal and recheck edit prefixes."""
from pathlib import Path
import itertools
import math
import re
import runpy
import sys

here = Path(__file__).resolve().parent
fn = runpy.run_path(str(here.parent/'9fn/measure.py'))
targets = [318044,318045,318046,318047]


def width(path):
    text=(path/'split/restart.dat').read_bytes()
    return float(re.search(rb'^rMaxLimit = (\S+)',text,re.M).group(1))


def changed_pairs(frame,old,new):
    for i,j in itertools.product(range(2,14),range(14,26)):
        a,b=frame[i][0],frame[j][0]
        def gap(count):
            return abs(int((a+64)*count/128)-int((b+64)*count/128))
        if abs(a-b)<old and gap(int(128/old))<=1 and gap(int(128/new))>1:
            yield f'{i}-{j}@{abs(a-b):.6f}'


def divergence(root):
    yield 'case seed order old_width fixed_width first old_cursor fixed_cursor cpp_cursor changed_ids excluded_at_start'.split()
    for row in fn['read'](root/'318040.bcm11/point_add.tsv'):
        case,seed,order=row['case'],row['seed'],row['order']
        name=f'{case}-{seed}-{order}'
        before=root/'318040.bcm11'/name
        after=root/'318044.bcm11'/name
        left,right=width(before),width(after)
        assert abs(left-(2+4*math.sqrt(8)))<1e-12
        assert abs(right-(2+3*math.sqrt(8)))<1e-12
        for p in (before,after):
            assert b'Rmaxlimit: 10.4853' in (p/'back/return.log').read_bytes()
        old,now,cpp=[fn['xyz'](p) for p in (before/'rs',after/'rs',after/'back/DATA')]
        assert all(now[i]==cpp[i] for i in range(4,11))
        for t in range(4,11):
            cursors=[fn['cursor'](p,t) for p in (before/'rs',after/'rs',after/'back')]
            assert cursors[1]==cursors[2]
            if old[t]!=cpp[t] or cursors[0]!=cursors[1]:
                changed=','.join(str(i) for i,(a,b) in enumerate(zip(old[t],cpp[t])) if a!=b)
                assert old[t-1]==now[t-1]
                excluded=','.join(changed_pairs(old[t-1],left,right))
                yield [case,seed,order,left,right,t,*cursors,changed or '-',excluded or '-']
                break
        else:
            yield [case,seed,order,left,right,0,*cursors,'-','-']


def tables(root):
    return {'grid': fn['encode'](divergence(root)),
            'prefixes':fn['encode'](fn['serial'](root,targets))}


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    for key,table in tables(Path(sys.argv[1])).items():
        (Path(sys.argv[2])/(key+'.tsv')).write_text(table)
