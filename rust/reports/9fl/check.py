"""Verify spherical populations, including empty owners, live histories and event records."""
from pathlib import Path
import hashlib
import math
import csv
import sys

here = Path(__file__).resolve().parent
driver = '337ee2f1993b1ace149b459854ce648d684bb18a'
jobs = {'population':317949, 'birth':317950}
results = {
    'population': ('source parent remove switch retry points shards empty negative routes messages source_retry',
                   [12694,5100,17530,2172,2584,41837,1407,414,762,52350,39711,11688]),
    'birth': ('free bound removed wall retry concurrent bonds breaks unsampled shards history later remote',
              [4167,4761,5684,3143,2655,129,2727,2099,357,1332,13493,13055,5467])
}


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(job, r, reactive):
    folder = job/r['variant']/r['seed']/r['case']
    fields = [('merged.tsv','frames'), ('counts.dat','counts'), ('observables.dat','observations'),
              ('changes.dat','changes') if reactive else ('centers.csv','centers')]
    for name, key in fields:
        assert sha(folder/name) == r[key+'_sha256']
    radius = 20 if reactive else 10
    for pose in rows(folder/'merged.tsv'):
        assert math.hypot(*(float(pose[k]) for k in 'xyz')) <= radius+1e-12
    assert len(list(folder.glob('restart-*/rank-*.bin'))) == int(r['shards'])
    rounds = messages = 0
    for rank in range(int(r['ranks'])):
        traffic = rows(folder/f'traffic-{rank}.tsv')
        exchange = rows(folder/f'exchange-{rank}.tsv')
        assert len(traffic) == len(exchange) == int(r['last'])-int(r['first'])
        for t,e in zip(traffic,exchange):
            assert t['step'] == e['step']
            assert int(e['allgather_calls']) == 2*int(t['flags'])
            assert int(e['alltoall_calls']) == 2*int(t['rounds'])
            rounds += int(t['rounds'])
            messages += int(t['messages'])
    if not reactive:
        assert rounds == int(r['routes']) and messages == int(r['messages'])


def check(root=None):
    lines = (here/'tables.sha256').read_text().splitlines()
    assert len(lines) == 2
    for line in lines:
        digest,name = line.split()
        assert sha(here/name) == digest
    for suite,n in jobs.items():
        reactive = suite == 'birth'
        variants = ('free bound cycle mixed shared sparse' if reactive else
                    'extinct renew burst parents mix shared sparse').split()
        labels = 'one four balanced hybrid first down up still thirds'.split()
        labels += ['born','later'] if reactive else ['split']
        want = {(case,seed,k) for case in variants for seed in ('1','17','832') for k in labels}
        table = rows(here/f'{suite}.tsv')
        columns,totals = results[suite]
        assert [sum(int(r[k]) for r in table) for k in columns.split()] == totals
        assert sum(int(r['last'])-int(r['first'])+1 for r in table) == (3510 if reactive else 3906)
        if root:
            job = root/f'{n}.bcm11'
            log = (job/'job.log').read_text().splitlines()
            assert log[:3] == ['Testing '+driver, 'Driver '+driver,'Spherical population domain_'+suite]
            assert log[-1] == 'exit=0'
            assert sha(job/f'{suite}.tsv') == sha(here/f'{suite}.tsv')
        full, joined = {}, {}
        for r in table:
            v,s,k = r['variant'],r['seed'],r['case']
            want.remove((v,s,k))
            ranks,steps = int(r['ranks']),int(r['last'])-int(r['first'])
            tail = 'changes_sha256' if reactive else 'centers_sha256'
            if reactive:
                assert int(r['remote']) <= int(r['later']) <= int(r['history'])
                assert int(r['concurrent']) <= int(r['retry'])
                if ranks == 1:
                    assert int(r['remote']) == 0
                if v == 'free':
                    assert int(r['free']) == 4*steps and r['bound']=='0'
                if v in ('bound','cycle'):
                    assert int(r['free']) == 0
            else:
                assert float(r['max_error']) < 2e-14
                if v=='extinct':
                    assert r['shards'] == r['empty']
                if v=='parents':
                    assert int(r['parent']) == 4*steps
                assert int(r['routes']) == ranks*steps*(2+(ranks-1).bit_length()+2*int(v not in variants[:3]))
            if k in ('one','four','balanced','hybrid','thirds'):
                fields = tuple(r[field] for field in ('frames_sha256','counts_sha256','observations_sha256',tail))
                assert full.setdefault((v,s),fields) == fields
            if v in variants[-3:]:
                assert joined.setdefault((s,k),(r[tail],r['counts_sha256'])) == (r[tail],r['counts_sha256'])
            if root:
                verify(job,r,reactive)
        assert not want
    print('408 runs, 2739 shards, 5467 remote child histories and 11688 source position retries')


if __name__ == '__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
