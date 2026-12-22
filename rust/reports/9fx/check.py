"""Check the two successive activations after each transfer."""
from collections import Counter
from itertools import product
from pathlib import Path
import re
import sys
import measure

here=Path(__file__).resolve().parent


def check(root):
    table=here/'counts.tsv'
    assert (here/'tables.sha256').read_text()==measure.digest(table)+'  counts.tsv\n'
    want=set(product(measure.jobs,('enter','exit'),('initial','alternate'),('1','5'),('1','17','123','832')))
    rows=measure.read(table)
    seen={}
    for r in rows:
        n=int(r['job'])
        key=tuple(r[k] for k in measure.keys)
        want.remove((n,*key))
        t=int(r['cut'])
        assert (r['scheme'],r['order'],t)==measure.jobs[n]
        x=r['cross']
        assert x==seen.setdefault(key,x)
        assert x in ['1','2','-']
        expected=0 if x=='-' else min(2,max(0,t-int(x)))
        assert int(r['at_cut'])==expected
        assert int(r['final'])==(0 if x=='-' else 2)
        # The ordinary comparison shares the same 32 inputs across all jobs.
        assert r['ordinary']==('ok' if x=='-' else 'cpp-failed')
        assert all(re.fullmatch('[0-9a-f]{64}',r[k]) for k in ('series_sha256','native_sha256'))
    assert not want and Counter(seen.values())=={'-':22,'1':6,'2':4}
    assert Counter(r['at_cut'] for r in rows)=={'0':156,'1':14,'2':22}
    if root:
        assert measure.encode(measure.measure(root))==table.read_text()
    print('32 ordinary comparisons, 192 diagnostic controls, 60 transfers, 576 continuations')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
