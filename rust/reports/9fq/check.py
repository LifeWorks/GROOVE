"""Validate every point restart transition in the worker matrix."""
import hashlib
from pathlib import Path
import re
import sys
import measure

here=Path(__file__).resolve().parent


def check(root):
    table=here/'workers.tsv'
    sha=hashlib.sha256(table.read_bytes()).hexdigest()
    assert (here/'tables.sha256').read_text()==f'{sha}  workers.tsv\n'
    want={(str(n),*map(str,scenario)) for group,n in measure.sources.items()
          for scenario in measure.scenarios(group)}
    rows=measure.read(table)
    prior=measure.prefix_map()
    for r in rows:
        want.remove(tuple(r[k] for k in ('job',*measure.fields)))
        assert (r['segments'],r['paired'])==('22','13')
        mode=r['mode']
        assert int(r['files'])==(229 if mode=='dynamic' else 219)
        assert int(r['population_edits'])==(26 if mode=='dynamic' else 0)
        assert all(re.fullmatch('[0-9a-f]{64}',r[k]) for k in list(r)[12:])
        grouped=(mode in ('axial','near_y','near_z') and r['case']=='history' and r['seed']=='1')
        assert r['native_vs_import']==('grouping' if grouped else 'exact')
        assert (r['tail_sha256']!=r['imported_sha256'])==grouped
        if mode in measure.prefixes:
            n=measure.prefixes[mode]
            assert int(r['original'])==n
            base=prior.pop((n,r['case'],r['seed'],r['order']))
            edits={f'edit{i}':base[f'edit{i}'] for i in range(4)}
            assert measure.signature(edits)==r['edits_sha256']
            assert base['final']==r['direct_sha256']
        else:
            assert r['original']=='-'
    assert not want and not prior and len(rows)==144
    assert [sum(int(r[k]) for r in rows) for k in list(rows[0])[5:10]]==[3168,1872,31696,14704,416]
    if root:
        audit=root/'318108.bcm11'
        log=(audit/'job.log').read_text()
        assert log.startswith('Testing 58861bafbd5c8a33fd3f0ee8561ede2aec200a4f\n') and log.endswith('exit=0\n')
        assert measure.table(root)==table.read_text()==(audit/'9fq/workers.tsv').read_text()
    print('144 point edit scenarios, 1872 paired segments, 31696 file comparisons and 6 product groupings')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
