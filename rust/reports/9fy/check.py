"""Check observations and preserve the independent reference outcomes."""
from itertools import product
from pathlib import Path
import re
import sys
import measure

here=Path(__file__).resolve().parent


def check(root):
    path=here/'counts.tsv'
    assert (here/'tables.sha256').read_text()==measure.digest(path)+'  counts.tsv\n'
    rows=measure.read(path)
    want=set(product(measure.schemes,('3','4','7'),('birthU','birthP','loss','both'),
                     ('1','17','123','832'),('0','1e6')))
    physics={}
    repeated={}
    for row in rows:
        n=int(row['job'])
        style=measure.schemes[n]
        k=tuple(row[x] for x in measure.keys)
        want.remove((n,*k))
        assert style==row['scheme']
        totals=tuple(int(row[x]) for x in ('births','deaths','changes'))
        assert physics.setdefault(k,totals)==totals
        assert all(x>=0 for x in totals)
        assert k[3]!='0' or totals[-1]==0
        assert k[1]!='loss' or totals[0]==0
        assert not k[1].startswith('birth') or totals[1]==0
        for x in ('series_sha256','restart_sha256'):
            assert re.fullmatch('[0-9a-f]{64}',row[x])
            assert repeated.setdefault((style,k,x),row[x])==row[x]
        for cut in '13':
            if row['import'+cut]=='RX1':
                assert k[1] in ('both','loss')
            else:
                assert row['import'+cut] in ('0','1')
            assert row['text'+cut] in ('0','1') and row['return'+cut] in ('0','1')
    assert not want and list(map(sum,zip(*physics.values())))==[854,24,176]
    for n in measure.schemes:
        selected=[r for r in rows if int(r['job'])==n]
        keys=['ordinary_or_diagnostic','text1','import1','return1','text3','import3','return3']
        compare=[sum(r[k]=='1' for r in selected) for k in keys]
        assert compare==([69,96,48,69,81,42,72] if n==318225 else [96,96,72,96,96,66,96])
        assert [sum(r[k]=='RX1' for r in selected) for k in ('import1','import3')]==[24,30]
        assert min(int(r['min']) for r in selected)==(-1 if n in (318223,318224) else 0)
    if root:
        assert measure.encode(measure.measure(root))==path.read_text()
    print('480 observed cases, 960 native and 960 RX1 continuations, 96 unlabelled controls')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
