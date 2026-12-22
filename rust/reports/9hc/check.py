"""Check three source permutations, including exact serial counters and motion."""
from itertools import product
from pathlib import Path
import sys
import measure as m

here=m.here


def check(root):
    table=here/'counts.tsv'
    assert (here/'tables.sha256').read_text()==m.b.sha(table)+'  counts.tsv\n'
    rows=m.b.read(table)
    old={(r['case'],r['seed']):r['physical_sha256'] for r in m.b.read(here.parent/'9fz/counts.tsv')
         if r['model']=='dual' and r['style']=='distinct'}
    assert len(old)==32
    todo=set(product(m.grid,m.cuts,old))
    traces={}
    for row in rows:
        kind,style=row['order'],row['style']
        key=(row['case'],row['seed'])
        todo.remove((kind,style,key))
        assert int(row['job'])==dict(zip(m.cuts,m.grid[kind]))[style] and int(row['cut'])==m.cuts[style]
        start,end,adds,a,b=map(int,[row[k] for k in ('initial','final','births','first','second')])
        assert start==2 and a+b==end==start+adds
        assert min(a,b)>=1 and adds>=0
        if row['case']=='first':
            assert b==1
        if row['case']=='second':
            assert a==1
        signature=row['physical_sha256']
        changed=kind=='reverse' and key[0] in ('first','second','both')
        assert (signature!=old[key])==changed
        assert traces.setdefault((kind,key),(signature,a,b))==(signature,a,b)
    assert len(rows)==288 and not todo
    for k in m.grid:
        subset=[v for (kind,_),v in traces.items() if kind==k]
        totals=[sum(v[i] for v in subset) for i in [1,2]]
        assert totals==([72,65] if k=='reverse' else [65,72])
    if root is not None:
        assert table.read_text()==m.table(root)
    print('288 independent source histories, 96 per permutation, 73 births per 32-case grid')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
