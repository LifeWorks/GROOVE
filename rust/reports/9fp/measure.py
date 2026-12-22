"""Compare serial outputs and table-building controls on the same planar input."""
import hashlib
from pathlib import Path
import runpy
import sys

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'9fn'))
import batches as b
fn=runpy.run_path(str(here.parent/'9fn/measure.py'))
encode=fn['encode']
source='694fcc45763b2f9a62fc4b7440f143a833d3648e'
driver='598af4c0930ec0c881dceb75745751acb1d1f479'
original='2caee598e2bbd729fb84020d615b509a8eb103d4'
moderate=[318147,318149,318151,318153,318154,318155,318156,318158,318160,318161,318163,318164,318166,318167,318168,318169]
high=[318053,318054,318055,318056,318057,318058,318059,318060,318061,318062,318063,318064,318065,318066,318067,318069]
instrumented='7b385ca03b31fa402d46aa2345cf942b85ce3548defd333af3fcc161a65f60d1'
controls=318185
fields='case seed order bonds native in_counts in_xyz in_rng out_counts out_xyz out_rng'.split()


def key(row):
    return tuple(row[x] for x in b.keys)


def raw(path):
    for part in ('DATA','RESTARTS','back/DATA','back/RESTARTS'):
        for p in sorted((path/part).rglob('*')):
            if not p.is_file():
                continue
            data=p.read_bytes()
            if p.name.startswith('rng_state'):
                assert len(data)==5000
                data=data[:4996]
            yield str(p.relative_to(path)),hashlib.sha256(data).hexdigest()


def diagnostic(root,n):
    job=b.completed(root,n,driver)
    assert b.sha(job/'cpp')==instrumented
    rows=b.read(job/'point_add.tsv')
    b.exchange(rows)
    result={key(r):r for r in rows}
    assert result.keys()==b.cases
    return job,result


def timeouts(root):
    workers=b.completed(root,318074,'f10c0272eb38c99e760ae2bb759486a76328a064')
    yield ['job',*b.keys,'stop','limit','native','import','edits_sha256','final_sha256']
    for n,m in zip(high,moderate):
        job=b.completed(root,n,original,exit_code=1,reference=True,reason='subprocess.TimeoutExpired')
        row,=b.read(root/f'{m}.bcm11'/'point_add.tsv')
        k=key(row)
        name='-'.join(k)
        path=job/name
        folder=workers/('flat-'+name)
        command=(job/'job.log').read_text().splitlines()[-2]
        assert 'timed out after 3599.' in command or 'timed out after 3600.' in command
        stop='return' if k[0]=='history' else 'parent'
        assert ("'-r', 'restart.dat'" in command)==(stop=='return')
        for inp in ['model.inp','cd.inp','rates.inp','d.inp','c.inp','contact.txt']:
            assert b.sha(path/inp)==b.sha(folder/inp)
        edits=[b.sha(folder/f'edit{i}/restart.rsdat') for i in range(4)]
        final=b.sha(folder/'direct/restart.rsdat')
        assert len(set(edits))==4 and final==b.sha(folder/'staged/restart.rsdat')==b.sha(folder/'tail/restart.rsdat')
        native=incoming='-'
        if stop=='return':
            assert edits==[b.sha(path/f'edit{i}/restart.rsdat') for i in range(4)]
            assert all(b.sha(path/d/'restart.rsdat')==final for d in ('staged','rs','resume'))
            for file in ['copy_numbers_time.dat','final_coords.xyz','rng_state']:
                assert b.sha(path/'from_cpp'/file)==b.sha(path/'rs'/file)
            native=incoming=1
        yield [n,*k,stop,3600,native,incoming,hashlib.sha256(''.join(edits).encode()).hexdigest(),final]


def tables(root):
    pair,peers=diagnostic(root,controls)
    comparisons=[['job',*b.keys,'files','all_sha256']]
    rows=[['job',*fields]]
    seen=set()
    for n in moderate:
        job=b.completed(root,n,source,reference=True)
        row,=b.read(job/'point_add.tsv')
        group=key(row)
        assert group not in seen and row==peers[group]
        seen.add(group)
        name='-'.join(group)
        left=dict(raw(job/name))
        right=dict(raw(pair/name))
        assert left==right,(n,[k for k in left.keys()|right.keys() if left.get(k)!=right.get(k)])
        assert all(k in left for k in ('DATA/restart.dat','back/DATA/restart.dat',
                                       'RESTARTS/rng_state1','back/RESTARTS/rng_state10'))
        combined=hashlib.sha256(encode(sorted(left.items())).encode()).hexdigest()
        comparisons.append([n,*group,len(left),combined])
        rows.append([n,*[row[k] for k in fields]])
    assert seen==b.cases
    direct=list(fn['serial'](root,moderate))
    replica=list(fn['serial'](root,[controls]))
    assert sorted(x[1:] for x in direct[1:])==sorted(x[1:] for x in replica[1:])
    table,=(pair/'survival').glob('rows_*.tsv')
    assert float.fromhex(table.stem.split('_')[3])==988.19/4
    return {'comparison':encode(comparisons),'moderate':encode(rows),'prefixes':encode(direct),
            'timeouts':encode(timeouts(root)), 'rate_988':table.read_text()}


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    for k,s in tables(Path(sys.argv[1])).items():
        (Path(sys.argv[2])/(k+'.tsv')).write_text(s)
