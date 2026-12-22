"""Keep the stock timeout and the moderate-rate control as separate outcomes."""
from pathlib import Path
import math
import sys
import measure
from measure import b

here=Path(__file__).resolve().parent
object_driver='8cb8205912e81cf8db6cc6a3fd887e3af8d7b285'


def check(root):
    b.hashes(here)
    moderate=b.read(here/'moderate.tsv')
    b.exchange(moderate)
    assert [int(r['job']) for r in moderate]==measure.moderate
    b.prefixes(b.read(here/'prefixes.tsv'),{int(r['job']):[measure.key(r)] for r in moderate})
    absences=b.read(here/'timeouts.tsv')
    comparisons=b.read(here/'comparison.tsv')
    assert [int(r['job']) for r in absences]==measure.high
    assert len(comparisons)==len(moderate)==len(absences)==16
    for case,missing,pair in zip(moderate,absences,comparisons):
        assert measure.key(case)==measure.key(missing)==measure.key(pair)
        assert pair['job']==case['job'] and int(pair['files'])==59
        assert missing['limit']=='3600'
        history=case['case']=='history'
        assert missing['stop']==('return' if history else 'parent')
        assert missing['import']==missing['native']==('1' if history else '-')
    grid=here/'rate_988.tsv'
    radii=[tuple(map(float,row.split())) for row in grid.read_text().splitlines()]
    assert b.sha(grid)=='a86d140b8261667bd1ee89ed72402481780befdbba1725419e3413687981bf82'
    assert len(radii)==352
    radius=2.
    for x,p in radii:
        assert x==radius and math.isfinite(p)
        radius+=math.sqrt(4.*0.1)/50
    assert [i for i,(_,p) in enumerate(radii,1) if p<0]==[291,338,345]
    if root is not None:
        for k,text in measure.tables(root).items():
            assert (here/(k+'.tsv')).read_text()==text,k
        control=b.completed(root,318477,object_driver)
        replay,=control.glob('rows_*.tsv')
        assert b.sha(replay)==b.sha(grid)
        progress=[line.split() for line in (control/'progress.tsv').read_text().splitlines()]
        assert sorted(int(r[0]) for r in progress)==list(range(352))
        assert all(radii[int(i)]==(float(r),float(p)) and float(t)>=0 for i,r,p,t in progress)
    print('16 reference timeouts, 16 moderate exchanges, 944 reference files, 352 archived radii')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
