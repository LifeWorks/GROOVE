"""Check the index reconstruction, release coupling and the prior regression tables."""
from pathlib import Path
import re
import sys
from measure import (original, layouts, pre, two, fix, driver, base, digest, read, job,
                     expected, measure, encode, table, failed, diagnostic)

here=Path(__file__).resolve().parent
release={318157:(True,1),318159:(True,3),318162:(False,1),318165:(False,3)}
controls={
  318146:('transit','b8264e25e7959874a102a7067255c1f98df8408c4cdc2accd2c03bfa1ad3b26b'),
  318148:('conditional_edits','f690389d946531cb5785f9cda57145f7a2d100071844bc6ddc6e50e429e57b79'),
  318150:('rigid_sequence','0111569014d63c6fcf4ae3d2642d5f4d757796515c811dfea56214f0af9c3201'),
  318152:('rigid_rates','d075eb287fec40b5cc0b71af2c05bc9c864311cdcdfbcbc32ccba12180adda02'),
}
baseline='6590846abc66f93a8b3c82c600a6b75fe8e802b955ab09bb7a77a1033c0c9821'


def coupled(root):
    for n,(early,step) in release.items():
        d=job(root,n,driver,ref=base)
        data=d/'state_release.tsv'
        assert digest(data)==baseline
        for row in read(data):
            case=d/'-'.join(row[k] for k in ['site','rate','order','mode'])
            assert digest(case/'rs/restart.rsdat')==digest(case/'native/restart.rsdat')
            for file in [case/'RESTARTS'/f'restart{step}.dat',case/'split/restart.dat']:
                body=file.read_text().split('#Reactions')[1].split('#All Molecules')[0]
                matches=re.findall(r'^(\d+) (\d+) (nonspecified|activate) *\n(\d+) ',body,re.M)
                label='activate' if row['mode']=='catalytic' else 'nonspecified'
                assert matches==([('0','0',label,'0'),('1','1','nonspecified','1')] if early else
                                 [('0','0','nonspecified','1'),('2','1',label,'0')]),(file,matches)
                links=re.findall(r'^1 (\d+) (\d+) 0 activate ',body,re.M)
                assert links==([('0','0') if early else ('2','1')]*2 if label=='activate' else [])


def check(root):
    data=here/'positions.tsv'
    assert digest(data)==(here/'positions.sha256').read_text().split()[0]
    rows=read(data)
    assert len(rows)==10
    for i,(name,layout) in enumerate(layouts):
        for r,n in zip(rows[2*i:2*i+2],[original[i],318139+i]):
            broken=n<318139
            assert int(r['job'])==n and r['layout']==name
            assert r['code']==((pre if i<3 else two) if broken else fix)
            assert (tuple(r[k] for k in ('tx','forward','reverse','switch'))==expected(layout))!=broken
            assert r['table_sha256']==(failed if broken else table)
            assert int(r['imports'])==32*int(not broken) and r['crosses']=='10'
    if root:
        assert encode(measure(root))==data.read_text()
        coupled(root)
        aborted=job(root,318134,pre,1,diagnostic)
        assert len(read(aborted/'compartment_switch.tsv'))==2
        for n,count in [(318144,712),(318145,614)]:
            log=(job(root,n,fix)/'job.log').read_text()
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==count
        for n,(name,sha) in controls.items():
            assert digest(job(root,n,fix,ref=base)/(name+'.tsv'))==sha,n
    print('160 reordered imports, 50 transfers, 96 bound/released comparisons and 768 continuations')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
