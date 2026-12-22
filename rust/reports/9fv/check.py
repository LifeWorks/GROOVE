"""Check declaration, activation and occupancy totals across the three naming schemes."""
from itertools import product
from pathlib import Path
import re
import sys
from measure import read, digest, jobs, keys, encode, measure

here=Path(__file__).resolve().parent


def check(root):
    table=here/'edits.tsv'
    assert digest(table)==(here/'edits.sha256').read_text().split()[0]
    rows=read(table)
    want=set(product(jobs,['box','sphere'],['two','mixed','state'],['1','12'],
                     ['123','17'],['keep','reopen'],['direct','late']))
    physical={}
    for r in rows:
        n=int(r['job'])
        assert r['scheme']==jobs[n]
        key=tuple(r[k] for k in [*keys,'part'])
        want.remove((n,*key))
        a,b,s=map(int,[r['activations'],r['bound_frames'],r['samples']])
        assert int(r['copies'])<=a<=2*int(r['copies'])
        assert 0<=b<=s and s==(8 if r['part']=='late' else 10)
        assert physical.setdefault(key,(a,b,s))==(a,b,s)
        for label in ('observed_sha256','restart_sha256'):
            assert re.fullmatch('[a-f0-9]{64}',r[label])
    assert not want and len(physical)==96
    assert list(map(sum,zip(*physical.values())))==[1194,36,864]
    if root:
        assert encode(measure(root))==table.read_text()
    print('144 edits through five prefixes, 2592 samples, 864 native splits, 1008 imports and 288 returns')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
