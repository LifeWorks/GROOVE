"""Check retained worker layouts, paired totals, output identities and numeric drift."""
from hashlib import sha256
from pathlib import Path
import re
import sys
import measure

here=Path(__file__).resolve().parent


def check(root):
    digests={line.split()[1]:line.split()[0] for line in (here/'tables.sha256').read_text().splitlines()}
    assert {p.name:sha256(p.read_bytes()).hexdigest() for p in here.glob('*.tsv')}==digests
    want={(str(n),group,*map(str,key)) for n,group in measure.sources.items()
          for key in measure.scenarios(group)}
    table=measure.read(here/'segments.tsv')
    counts=[0]*5
    for r in table:
        want.remove(tuple(list(r.values())[:6]))
        edit=r['group']=='rigid_edits'
        plan=list(measure.plan(edit))
        assert len(plan)==int(r['segments'])==(25 if edit else 13)
        assert sum(ref!='-' for _,_,ref,_,_ in plan)==int(r['paired'])==(15 if edit else 9)
        assert int(r['files'])=={'318195':210,'318196':284,'318197':192,'318198':192}[r['job']]
        assert int(r['contests'])==int(r['population_edits'])==0
        assert 0<=float(r['max_abs'])<4e-14 and (int(r['fields'])>0)==(float(r['max_abs'])>0)
        assert 0<=int(r['bound_orders'])<=(2 if edit else 0)
        for j,k in enumerate(('segments','paired','files','fields','bound_orders')):
            counts[j]+=int(r[k])
        assert all(re.fullmatch('[0-9a-f]{64}',v) for v in list(r.values())[-3:])
    assert not want and counts==[1614,1062,22224,9676,9]
    assert sum(int(r['bound_orders'])>0 for r in table)==6
    assert sum(int(r['fields'])>0 for r in table)==77
    controls=measure.read(here/'controls.tsv')
    assert {int(r['job']):(int(r['baseline']),r['table']) for r in controls}==measure.prior
    assert [int(r['entries']) for r in controls]==[32,1056,48,96,96,24]
    if root:
        for name,fn in [('segments',measure.data),('controls',measure.controls)]:
            assert measure.encode(fn(root))==(here/(name+'.tsv')).read_text()
    print('102 cases, 1614 segments, 1062 paired segments, 22224 exact files and six repeated tables')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
