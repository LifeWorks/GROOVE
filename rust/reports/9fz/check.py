"""Check the complete rigid observation matrix with optional raw PBS replay."""
from itertools import product
from pathlib import Path
import re
import sys
import measure

here=Path(__file__).resolve().parent


def cases():
    seeds='123 1 2 3'.split()
    basic='random far growth held cycle'.split()
    bulk=set(product(['birth','both'],basic,seeds))|set(product(['both'],['loss','replace'],seeds))
    dual=set(product(['dual'],'first second both random far wall equal distinct'.split(),seeds))
    anchors=set(product(['small','cluster'],['random','far','wall'],seeds))
    anchors.update(product(['cluster'],['growth'],seeds))
    for tag,mode,seed in product(['small','cluster'],['held','escape'],seeds):
        anchors.add((tag,mode+seed,seed))
    anchors.update(('cluster','partial'+str(n),str(n)) for n in range(1,5))
    return bulk,dual,anchors


def check(root):
    path=here/'counts.tsv'
    assert (here/'tables.sha256').read_text()==measure.sha(path)+'  counts.tsv\n'
    rows=measure.read(path)
    assert len(rows)==384
    groups=cases()
    expected={(str(n),style,*k) for ids,keys in zip(measure.batches,groups)
              for n,style in zip(ids,measure.styles) for k in keys}
    physics={}
    for row in rows:
        tag,case,seed=k=tuple(row[field] for field in measure.identity)
        expected.remove((row['job'],row['style'],*k))
        assert row['cut']==('1' if row['style']=='shared' else '3')
        assert row['layout']=={'both':'18','birth':'18','dual':'20','small':'15','cluster':'15'}[tag]
        start,end,adds,removes=[int(row[f]) for f in ['initial','final','births','losses']]
        assert min(start,end,adds,removes)>=0 and start+adds-removes==end
        assert not removes or tag in ('both','small','cluster')
        assert all(row[f]=='1' for f in ('native','to_cpp','obs','rng','counts'))
        assert row['from_cpp']==str(int(tag!='both'))
        assert row['xyz']==str(int(k!=('both','replace','123')))
        for field in ('physical_sha256','restart_sha256'):
            assert re.fullmatch(r'[a-f0-9]{64}',row[field])
        facts=(adds,removes,row['physical_sha256'])
        assert physics.setdefault(k,facts)==facts
    assert not expected and len(physics)==128
    assert [[sum(physics[k][i] for k in keys) for i in (0,1)] for keys in groups]==[[53,5],[73,0],[44,0]]
    if root is not None:
        assert path.read_text()==measure.table(root)
    print('128 cases in three label modes, 384 native splits and C++ returns, 300 imports, 84 RX1 requirements')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
