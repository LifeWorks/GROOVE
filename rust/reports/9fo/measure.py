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
    yield 'case seed order old_width fixed_width first_change first_return old_cursor cpp_cursor changed_ids excluded_at_start'.split()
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
        def trajectory(path,returned):
            data=fn['xyz'](path/'DATA' if returned else path)
            return {t:(data[t],(path/f'RESTARTS/rng_state{t}').read_bytes()[:4996])
                    for t in range(4 if returned else 2,11)}
        old=trajectory(before/'rs',False)
        original=trajectory(before/'back',True)
        now=trajectory(after/'rs',False)
        reference=trajectory(after/'back',True)
        assert all(now[t]==reference[t] for t in reference)
        # Each return starts from its own exported step 3 parent.
        assert fn['xyz'](before/'rs')[1]==fn['xyz'](after/'rs')[1]
        first=next((t for t in now if old[t]!=now[t]),0)
        t=next((t for t in original if old[t]!=original[t]),0)
        if t:
            changed=','.join(str(i) for i,(a,b) in enumerate(zip(old[t][0],original[t][0])) if a!=b)
            excluded=','.join(changed_pairs(old[t-1][0],left,right))
        else:
            changed=excluded=''
        cursors=[fn['cursor'](p,t or 10) for p in (before/'rs',before/'back')]
        yield [case,seed,order,left,right,first,t,*cursors,changed or '-',excluded or '-']


def tables(root):
    return {'grid': fn['encode'](divergence(root)),
            'prefixes':fn['encode'](fn['serial'](root,targets))}


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    for key,table in tables(Path(sys.argv[1])).items():
        (Path(sys.argv[2])/(key+'.tsv')).write_text(table)
