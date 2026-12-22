"""Check the complete sphere turnover grid and the separate serial control."""
from collections import Counter
from itertools import product
from pathlib import Path
import re
import sys
import measure as m

here=m.here


def check(root):
    names=['histories','reference']
    expected=''.join(f"{m.b.digest(here/(name+'.tsv'))}  {name}.tsv\n" for name in names)
    assert (here/'tables.sha256').read_text()==expected
    rows,reference=[m.b.read(here/(name+'.tsv')) for name in names]
    axes=[['3','4','7'],['birthU','birthP','loss','both'],['1','17','123','832'],['0','1e6']]
    histories=set(product(*axes))
    keys=set(product(m.labels,histories))
    motion={}
    for r in rows:
        n=int(r['job'])
        key=tuple(r[k] for k in m.b.keys)
        keys.remove((n,key))
        assert r['style']==m.labels[n]
        assert r['frames']=='11' and r['native']==r['readback']=='2'
        assert int(r['points'])>0 and 0<float(r['furthest'])<=160.000001
        assert int(r['final'])==2+int(r['births'])-int(r['deaths'])
        assert all(re.fullmatch('[a-f0-9]{64}',r[k]) for k in ('motion_sha256','obs_sha256','restart_sha256'))
        values=[r[k] for k in 'motion_sha256 points furthest final births deaths active bonds'.split()]
        assert motion.setdefault(key,values)==values
    assert not keys and len(motion)==96 and len(rows)==480
    assert sum(int(r['points']) for r in rows)==125885
    for n in m.labels:
        group=[r for r in rows if int(r['job'])==n]
        assert [sum(int(r[k]) for r in group) for k in ['births','deaths','bonds']]==[438,27,219]
    births={key for key in histories if key[1].startswith('birth')}
    for r in reference:
        key=tuple(r[k] for k in m.b.keys)
        births.remove(key)
        assert motion[key][-5:]==[r[k] for k in 'final births deaths active bonds'.split()]
        assert all(r[k]=='1' for k in 'xyz header native1 native3 observables text1 text3 return_obs1 return_obs3'.split())
        assert r['rng_diff']=='-'
        assert r['to_cpp1']==r['to_cpp3']==r['from_cpp3']==r['import_obs3']==str(int(r['mode']=='birthU'))
        assert r['from_cpp1']==r['import_obs1']==str(int(r['counts_diff']!='1'))
    assert not births and len(reference)==48
    assert Counter((r['mode'],r['counts_diff']) for r in reference)=={
        ('birthU','-'):24,('birthP','1'):18,('birthP','2'):6}
    if root is not None:
        for name,data in m.results(root).items():
            assert (here/(name+'.tsv')).read_text()==data,name
    print('480 histories, 125885 positions, 960 native and RX1 splits each, 48 serial controls with 24 count differences')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
