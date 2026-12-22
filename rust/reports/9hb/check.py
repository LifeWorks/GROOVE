"""Check both rate grids and the sampled C++ return, preserving unavailable data."""
import csv
from hashlib import sha256
from pathlib import Path
import math
import sys

here=Path(__file__).resolve().parent
old=here.parent/'9fp'
revision='b6cc89878de0af253af332a2c93d6ada6566725a'


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def sha(p):
    return sha256(p.read_bytes()).hexdigest()


def check(root):
    checks={line.split()[1]:line.split()[0] for line in (here/'tables.sha256').read_text().splitlines()}
    assert checks=={p.name:sha(p) for p in here.glob('*.tsv')}
    rows=read(here/'replay.tsv')
    idx=0
    if root is not None:
        replay=root/'318517.bcm11'
        log=(replay/'job.log').read_text().splitlines()
        assert log[0]=='Testing '+revision and log[-1]=='exit=0'
        assert sha(replay/'plane_replay.tsv')==sha(here/'replay.tsv')
    for rate,source in [('original','timeouts'),('matched','prefixes')]:
        data=read(old/(source+'.tsv'))
        assert len(data)==16
        for previous in data:
            row=rows[idx]
            idx+=1
            key=[row[k] for k in ('case','seed','order')]
            assert key==[previous[k] for k in ('case','seed','order')]
            assert row['control']==previous['job'] and row['group']==rate
            assert all(row[k]=='1' for k in ('native','readback','prior_edits','prior_final'))
            assert row['imported']==('1' if rate=='matched' or key[0]=='history' else 'na')
            assert row['returned']==('1' if rate=='matched' else 'na')
            if rate=='matched':
                edits=''.join(previous[f'edit{i}'] for i in range(4))
                assert sha256(edits.encode()).hexdigest()==row['edits']
                assert row['final']==previous['final'] and row['xyz']==previous['xyz']
            else:
                assert row['edits']==previous['edits_sha256'] and row['final']==previous['final_sha256']
            if root is not None:
                p=replay/'-'.join([rate,*key])
                for arm in ('rs','resume','staged'):
                    assert sha(p/arm/'restart.rsdat')==row['final']
                for file in ('copy_numbers_time.dat','final_coords.xyz','rng_state'):
                    assert sha(p/'readback'/file)==sha(p/'resume'/file)
                    if row['imported']=='1':
                        assert sha(p/'imported'/file)==sha(p/'rs'/file)
                assert sha(p/'rs/rng_state')==row['rng'] and sha(p/'rs/final_coords.xyz')==row['xyz']
                if rate=='matched':
                    peer=root/(row['control']+'.bcm11')/'-'.join(key)/'back'
                    for name in ('restart.dat','rng_state'):
                        assert sha(p/'split'/name)==sha(peer/name)
                    assert sha(peer/'DATA/final_coords.xyz')==row['xyz']
    assert idx==len(rows)==32
    grid=[tuple(map(float,line.split())) for line in (old/'rate_988.tsv').read_text().splitlines()]
    assert len(grid)==352
    for case,k,n in [('moderate',988.19/4,100),('high',250000,4)]:
        file=here/(case+'.tsv')
        if root is not None:
            sample=root/'318490.bcm11'
            assert sha(file)==sha(sample/case/'sample.tsv')
            log=(sample/'job.log').read_text().splitlines()
            assert log[-1]=='exit=124' and 'Stock match 25 files and 100 exact requested values' in log
        actions=[s.split() for s in file.read_text().splitlines()]
        assert len(actions)==2*n+(case=='high')
        assert len({r[2] for r in actions[::2]})==len(actions[::2])
        for request,result in zip(actions[::2],actions[1::2]):
            assert request[0]=='request' and result[0]=='result' and request[1:]==result[1:4]
            radius,expected=grid[int(result[2])]
            assert float(result[1])==k and float(result[3])==radius
            assert math.isfinite(float(result[4])) and float(result[5])>0
            if case=='moderate':
                assert float(result[4])==expected
        if case=='high':
            assert actions[-1][:3]==['request','250000','269']
    print('32 exact edit histories, 24 archived imports, 16 complete archived returns, high-rate return remains incomplete')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
