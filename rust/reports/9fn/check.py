"""Check projected retries, two planar batches and mixed serial exchanges."""
from pathlib import Path
import itertools
import sys
import batches as b
import measure

here=Path(__file__).resolve().parent
code='2beb7cfe0b556dbbb6d1b077d6c29fd1ffd3f428'
initial='180a35c4470f9ec03b153b95f0d691680c8b0ab9'
driver='214968a41ef9f0b4f292cd651bb64264b0269163'
exchange='834761a942cefe4aba57dce0a694903c4bfa0f5f'
fix='1a50cacb758b9067127b24f437f3a1c6c7af47cd'
groups=[
    ('flat',318014,318026,'sourced',[960,413,274,53,106,0,0,0,369,178,1592,6603,6451,0,56,1417],95),
    ('combined',318015,318027,'simultaneous',[1920,121,70,51,6,0,0,0,417,233,3184,28043,27643,0,112,1414],342)
]


def check(root):
    b.hashes(here)
    for mode,old,n,reason,totals,saved in groups:
        rows=b.read(here/(mode+'.tsv'))
        job=None
        if root:
            first=b.completed(root,old,initial,exit_code=1,reason='AssertionError: '+reason)
            job=b.completed(root,n,driver)
            assert b.read(job/'additions.tsv')==rows
            assert b.read(first/'additions.tsv')==[r for r in rows if r['seed'] in ('1','17','832','5')]
        b.domain(rows,mode,totals,saved,job)
    b.exchange(b.read(here/'first.tsv'),[('history','2',o) for o in b.orders])
    b.exchange(b.read(here/'fixed.tsv'))
    b.prefixes(b.read(here/'prefixes.tsv'),{318029:b.cases})
    want=set(itertools.product(b.orders,range(4,11)))
    for r in b.read(here/'projection.tsv'):
        step=int(r['step'])
        want.remove((r['order'],step))
        assert r['cpp_cursor']==r['fixed_cursor']
        if step==4:
            assert r['changed_ids']=='-' and r['old_cursor']==r['cpp_cursor']
        if step==5:
            assert r['changed_ids']=='3,12,14' and (r['old_cursor'],r['cpp_cursor'])==('22','34')
            assert float(r['old_xy'])<2<float(r['old_distance']) and float(r['cpp_xy'])>2
    assert not want
    if root:
        for n,revision,tests in [(318012,code,699),(318013,code,605),(318030,fix,701),(318031,fix,606)]:
            b.completed(root,n,revision,tests=tests)
        before=b.completed(root,318017,exchange,exit_code=1,reason='AssertionError: (14, 16)',reference=True)
        after=b.completed(root,318029,fix,reference=True)
        for path,table in [(before,'first'),(after,'fixed')]:
            assert b.sha(path/'point_add.tsv')==b.sha(here/(table+'.tsv'))
        for key,table in measure.tables(root).items():
            assert table==(here/(key+'.tsv')).read_text()
    print('432 planar/mixed segments, 16 mixed round trips, 64 prefixes and 256 RNG comparisons')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
