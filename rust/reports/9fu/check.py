"""Check the event histories and label sharing with or without the PBS outputs."""
from pathlib import Path
from itertools import product
import re
import sys
from measure import (read, encode, measure, digest, baseline, jobs, dimensions,
                     columns, values, version, keys)

here=Path(__file__).resolve().parent


def check(root):
    file=here/'counts.tsv'
    assert digest(file)==(here/'counts.sha256').read_text().split()[0]
    rows=read(file)
    assert len(rows)==768 and len(set(jobs.values()))==8
    want=set(product(jobs,*dimensions))
    dynamics={}
    series={}
    samples=0
    events=0
    for row in rows:
        n=int(row['job'])
        key=tuple(row[k] for k in keys)
        want.remove((n,*key))
        early,step,returning=jobs[n]
        assert (early,step,returning)==tuple(int(row[k]) for k in ('early','step','returning'))
        scheme,site,rate,order,mode=key
        assert int(row['layout'])==(5 if scheme=='bond' else 44)
        floor=baseline(row,early,returning)
        assert int(row['floor'])==floor
        changes,bonds=[list(map(int,row[k])) for k in ('switches','bonds')]
        assert len(changes)==len(bonds)==11 and changes==sorted(changes)
        assert changes[0]==bonds[0]==0 and changes[-1]<=2 and max(bonds)<=1
        assert all(x+y<=2 for x,y in zip(changes,bonds))
        if rate=='0':
            assert bonds[1]==1 and changes[-1]==(2 if mode=='catalytic' else 0)
            if mode=='catalytic':
                assert changes[:5]==[0,0,1,1,2]
        if rate=='1e10':
            assert changes[1]==2 and not any(bonds)
        # All declaration, naming, target and cut variants must retain the
        # switch and bond sequence for this physical case.
        assert dynamics.setdefault(key[1:],(changes,bonds))==(changes,bonds)
        signature=(tuple(columns(scheme)),tuple(tuple(values(row,floor,c,b)) for c,b in zip(changes[1:],bonds[1:])))
        sha=row['observations_sha256']
        assert re.fullmatch(r'[a-f0-9]{64}',sha) and series.setdefault(signature,sha)==sha
        events+=changes[-1]
        samples+=10+int(scheme!='distinct')
    assert not want and len(dynamics)==24 and len(series)==len(set(series.values()))
    if root:
        assert encode(measure(root))==file.read_text()
        for n,count in [(318177,714),(318178,616)]:
            log=(root/f'{n}.bcm11/job.log').read_text()
            assert log.startswith('Testing '+version+'\n') and log.endswith('exit=0\n')
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==count
    print(f'768 runs, {events} switches across variants, {samples} fresh samples, {len(series)} output series and 2304 continuations')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
