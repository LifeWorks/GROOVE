"""Check additions to axial models, regression controls and matched returns."""
import io
import itertools
import runpy
from pathlib import Path
import sys
import measure

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'9fn'))
import batches as b

code='f4b0f2e629ab3d63f92724bd2ee4f485a1b0cd28'
driver='e5cecf65ca9d5a6f1672e2b55d6b341665d56a3f'
narrow='331148916c8d75522eff6579719e2b6933bf602b'
wide='8d803b7d03c2619218e1917f11ad7c800df7f032'
fixed='33f5fd7a1970a67bd4453d11c530144909cb109c'
groups=[
    ('axial',318035,[1360,545,295,37,216,0,0,0,343,175,3184,3370,2765,0,112,966,152,0],101),
    ('axial_bulk',318036,[1360,188,84,28,76,0,0,0,419,231,3184,8174,7646,0,112,1180,28,1128],155)
]
returns={('history','1'):8,('history','2'):5,('history','7'):4,('release','123'):7}


def controls():
    many=b.read(here/'many.tsv')
    assert len(many)==48 and all(r['outcome']=='same' for r in many)
    transfer=b.read(here/'transfer.tsv')
    assert len(transfer)==168 and sum(int(r['switches']) for r in transfer)==8
    for r in transfer:
        assert r['cpp']==r['rust'] and r['native']==r['from_cpp']==r['to_cpp']=='1'
    groups={}
    want=set(itertools.product('AR',('1','17','123','832'),('rayon','mpi','hybrid','halo')))
    for r in b.read(here/'results.tsv'):
        k=r['promoter'],r['seed']
        want.remove((*k,r['mode']))
        assert groups.setdefault(k,r['sha256'])==r['sha256']
    assert not want


def grid():
    want=b.cases.copy()
    for r in b.read(here/'grid.tsv'):
        key=tuple(r[k] for k in b.keys)
        want.remove(key)
        assert int(128/float(r['old_width']))==9 and int(128/float(r['fixed_width']))==12
        assert int(r['first_change'])=={('history','1'):8,('release','1'):3}.get(key[:2],2)
        t=returns.get(key[:2],0)
        assert int(r['first_return'])==t
        assert (r['old_cursor']!=r['cpp_cursor'])==bool(t)
        assert (r['changed_ids']!='-')==bool(t)
        assert (r['excluded_at_start']!='-')==bool(t)
        if t==4:
            assert '10-21@12.015305' in r['excluded_at_start']
    assert not want


def compare_originals(root):
    for n,rev,tests in [(318032,code,703),(318033,code,608),(318048,fixed,705),(318049,fixed,608)]:
        b.completed(root,n,rev,tests=tests)
    matrix=runpy.run_path(str(here.parent/'9fg/measure.py'))['matrix']
    out=io.StringIO()
    matrix(b.completed(root,318034,code),out)
    assert out.getvalue()==(here.parent/'9fg/tracks.tsv').read_text()
    for i in range(3):
        job=b.completed(root,318037+i,narrow,exit_code=1,reason='CalledProcessError',reference=True)
        name='history-1-rate-first'
        assert 'Cannot fit complex 1 into simulation volume' in (job/name/'cpp.log').read_text(errors='replace')
        wider=root/f'{318040+i}.bcm11'/name
        for f in ('model.inp','contact.txt','A.mol','R.mol','C.mol','D.mol'):
            assert (job/name/f).read_bytes().replace(b'[128,8,8]',b'[128,16,8]')==(wider/f).read_bytes()
    for n,rev,table in [(318040,wide,'first'),(318041,wide,'axial_first'),(318042,wide,'bulk_first'),
                        (318044,fixed,'fixed'),(318045,fixed,'axial_first'),(318046,fixed,'bulk_first'),
                        (318047,fixed,'../9fn/fixed')]:
        job=b.completed(root,n,rev,exit_code=int(n==318040),reference=True)
        assert b.sha(job/'point_add.tsv')==b.sha(here/(table+'.tsv'))
    for n,table in [(318050,'many.tsv'),(318051,'transfer.tsv'),(318052,'results.tsv')]:
        job=b.completed(root,n,fixed,reference=n!=318052)
        assert b.sha(job/table)==b.sha(here/table)
    b.completed(root,318070,'1e9ae88e0e27c173d8a17c5a259a653002ed55e7',exit_code=1,reason='assert old[t-1]==now[t-1]')
    rebuilt=b.completed(root,318071,'3f2679627222843723eb7d170937b84cade22492')
    for key,table in measure.tables(root).items():
        assert table==(here/(key+'.tsv')).read_text()==(rebuilt/'9fo'/(key+'.tsv')).read_text()


def check(root):
    b.hashes(here)
    for mode,n,totals,saved in groups:
        rows=b.read(here/(mode+'.tsv'))
        job=b.completed(root,n,driver) if root else None
        if root:
            assert b.read(job/'additions.tsv')==rows
        b.domain(rows,mode,totals,saved,job)
    b.exchange(b.read(here/'first.tsv'),[(*k,o) for k in returns for o in b.orders])
    for key in ['fixed','axial_first','bulk_first']:
        b.exchange(b.read(here/(key+'.tsv')))
    b.prefixes(b.read(here/'prefixes.tsv'),{n:b.cases for n in measure.targets})
    grid()
    controls()
    if root:
        compare_originals(root)
    print('576 segments, 48 axial and 16 mixed round trips, 256 prefixes and 1024 RNG comparisons')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
