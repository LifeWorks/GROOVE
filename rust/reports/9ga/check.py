"""Repeat the evidence checks from the repository alone for a pinned overnight run."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from measure import affinity, digest, jobs, read, reports


def checksums(folder):
    items = {}
    for line in (folder/'evidence.sha256').read_text().splitlines():
        expected, name = line.split('  ', 1)
        assert name == Path(name).name and name not in items
        assert digest(folder/name) == expected, name
        items[name] = expected
    assert set(items) == {p.name for p in folder.iterdir()
                          if p.suffix in ('.tsv','.sha256','.zip') and p.name!='evidence.sha256'}


def serial(folder, paths, rev, review_release=False):
    def data(name):
        return read(folder/(name+'.tsv'))
    rows = data('core')
    assert len(rows)==len({r['test'] for r in rows})==45
    for row in rows:
        test = row['test']
        key = 'space_retry' if test=='space' and 'space_retry' in paths else test
        assert row['job']==paths[key].name
        assert row['outcome']==('exit=1' if folder.name=='9ga' and test=='downstream' else 'exit=0')
    archives = (folder/'packages.sha256').read_text().splitlines()
    assert len(archives)==2 and all(re.fullmatch('[a-f0-9]{64}  nerdss-.*'+rev[:12]+r'.*\.tar\.gz',s) for s in archives)
    for name, length in [('suite',23), ('secondary',68)]:
        tests = data(name)
        assert len(tests)==length and all(r['exit']=='0' for r in tests)
        assert len({r['input'] for r in tests})==length
        assert tests==read(reports/'9cr'/(name+'.tsv'))
    assert sum(r['result'].startswith('passed') for r in data('secondary'))==66
    series = data('rayon')
    old = read(reports/'9cr/rayon.tsv')
    assert len(series)==len(old)==75
    assert len({r['input'] for r in series})==25
    for i in range(0,75,3):
        group = series[i:i+3]
        assert [r['threads'] for r in group]==['1','2','4']
        assert len({(r['input'],r['step'],r['sha256']) for r in group})==1
    assert [row['input'] for row,prior in zip(series,old) if row!=prior]==['trimer/parm_autodiff_hetTri.inp']*3
    common = data('baseline')
    if review_release:
        assert folder == reports/'9gc'
        sys.path.insert(0, str(folder/'offset'))
        from release_review import verify
        verify(common)
    else:
        assert len(common)==62 and all(r['same']=='1' and r['previous']==r['current'] for r in common)
    tasks = {(r['input'],str(seed)) for r in data('suite') for seed in (1,17,123,4096)}
    def case(r):
        return (r['input'],r['seed'])
    for name in ('continuation','downstream'):
        assert len(data(name))==92 and set(map(case,data(name)))==tasks
    assert all(r['exit']=='0' for r in data('continuation'))
    assert sum(int(r['atoms']) for r in data('downstream'))==253028
    hashes = {case(r):r['sha256'] for r in data('continuation')}
    for name in ('psf','segments'):
        segments = data(name)
        assert len(segments)==368
        assert {(case(r),r['segment']) for r in segments}=={
            (k,s) for k in tasks for s in ['full','first','last','readback']}
    assert all(hashes[case(r)]==r['candidate'] for r in segments if r['segment']!='first')
    diffs = [r for r in segments if r['baseline']!=r['candidate']]
    assert Counter(r['segment'] for r in diffs)==dict(first=6,full=4,last=4,readback=4)
    assert Counter(r['segment'] for r in data('weights'))==dict(first=24,full=7,last=7,readback=7)
    slots = {(case(r), '97' if r['segment']=='first' else '200'):r for r in diffs if r['segment'] in ('first','full')}
    assert len(data('pivots'))==len(slots)==10
    for row in data('pivots'):
        match = slots.pop((case(row),row['split']))
        assert match['baseline']==row['baseline']==row['parent']
        assert match['candidate']==row['candidate']==row['changed']
        assert row['direct400']==row['old400']==row['new400']
    print('23 primary, 66 secondary and two blocked, 75 Rayon runs, 92 continuations and ten checkpoint comparisons')


def parallel(folder):
    subprocess.run([sys.executable,'-B',reports/'9cv/exchange.py','--report',folder],check=True)
    rows = [r for r in read(folder/'traffic.tsv') if r['case']=='balanced']
    assert [int(r['load_before']) for r in rows]==[512,0,0,0]
    assert [int(r['load_after']) for r in rows]==[128,128,127,129]
    affinity.check(base=folder)
    rendered = subprocess.check_output([sys.executable,'-B',reports/'9cl/scaling.py',folder/'timings.tsv'])
    assert rendered==(folder/'scaling.tsv').read_bytes()


def accounting(folder):
    def data(name):
        return read(folder/(name+'.tsv'))
    jobs, receipts, status, tables = map(data, ('queue','receipts','outcomes','tables'))
    assert len(jobs)==len(receipts)==len(status)
    entries = Counter((r['job'],r['test']) for r in tables)
    assert len({(r['job'],r['file']) for r in tables}) == len(tables)
    for j,s,r in zip(jobs,status,receipts):
        assert all(j[k]==r[k]==s[k] for k in ('job','test'))
        assert j['queue']==r['queue'] and r['state']=='F' and r['ended']!='-'
        assert r['exit']==s['scheduler']
        assert re.fullmatch('[0-9a-f]{64}', s['log_sha256'])
        assert entries.pop((j['job'],j['test']),0)==int(s['tables'])
    assert not entries
    failed = Counter(r['scheduler'] for r in status)
    stale = {s['job'] for s in status if s['scheduler']!=s['shell']}
    if folder.name=='9ga':
        assert len(tables)==329 and len(jobs)==217
        assert failed=={'0':193,'1':21,'-29':2,'101':1}
        assert stale=={'318379','318452'}
        assert {(r['job'],r['file']) for r in tables if r['lines']=='0'}=={
            ('318332','psf.tsv'),('318379','point_add.tsv')}
    else:
        assert not stale
    history = data('rayon_history')
    assert [r['point'] for r in history]==['parent','changed']
    for row, origin in zip(history, [reports/'9cr',folder]):
        workers = [r for r in read(origin/'rayon.tsv') if r['input']==row['input']]
        assert len(workers)==3 and all(r['sha256']==row['snapshot']==row['observed'] for r in workers)
    checks = data('statistics')
    assert len(checks)==9 and sum(int(r['rows']) for r in checks)==186
    assert all(int(r['rows'])==int(r['pass'])+int(r['fail']) and r['other']=='0' for r in checks)
    assert [(r['test'],r['pass'],r['fail']) for r in checks if r['fail']!='0']==[('domain_planes','27','1')]
    for test,n in [('domain_physics',7),('domain_planes',28),('domain_lateral',21)]:
        values = data(test)
        assert len(values)==n
        p, = [r for r in tables if r['test']==test and r['file']=='intervals.tsv']
        assert p['sha256']==digest(folder/(test+'.tsv'))
        for row in values:
            lower,upper,margin = (float(row[k]) for k in ('lower','upper','margin'))
            assert lower<=upper and margin>0
            assert (row['pass']=='1')==(-margin<=lower and upper<=margin)
    miss, = [r for r in data('domain_planes') if r['pass']=='0']
    assert [miss[k] for k in ('model','metric','method','lower','upper','margin')]==[
        'combined','free_R','paired','-0.084770368','0.013702615','0.080000000']
    print(len(jobs), 'terminal receipts', dict(failed), len(tables), 'tables, 185/186 interval checks')


def comparisons(folder):
    def data(name):
        return read(folder/(name+'.tsv'))
    rows = data('bodies')
    assert len(rows)==len({(r['style'],r['model'],r['case'],r['seed']) for r in rows})==384
    for row in rows:
        assert all(row[k]=='1' for k in ['counts','rng','obs','native','to_cpp'])
        assert (row['xyz']=='0')==((row['model'],row['case'],row['seed'])==('both','replace','123'))
        blocked = row['model']=='both' or (folder.name=='9ga' and row['model']=='birth')
        assert row['from_cpp']==str(int(not blocked))
    contacts = data('contacts')
    def by_contact(row):
        return row['boundary'], row['dx'], row['seed']
    assert len({by_contact(r) for r in contacts}) == 32
    assert sorted(contacts, key=by_contact) == sorted(read(reports/'9ez/contacts.tsv'), key=by_contact)
    def matched(group, fields, success='ok'):
        return sum(all(r[k]==success for k in fields.split()) for r in group)
    assert matched(contacts,'fresh original reload resumed returned reopened back')==29
    for suffix,rate,prefix,cluster in [('',50,22,0),('_reference',64,32,24)]:
        rates = data('surface_rates'+suffix)
        additions = data('surface_prefix'+suffix)
        ring = data('surface_cluster'+(suffix or '_plain'))
        assert len(rates)==64 and matched(rates,'first second')==rate
        assert len(additions)==32 and matched(additions,'fresh park pulse active grown')==prefix
        assert len(ring)==24 and matched(ring,'count xyz rng','-')==cluster
    for suffix,n in [('',46),('_surface',62),('_center',48),('_both',64)]:
        timeline = data('surface_timeline'+suffix)
        assert len(timeline)==64 and matched(timeline,'exact','3')==n
    cycles = data('surface_cycles_threshold')
    assert len(cycles)==matched(cycles,'count xyz rng','-')==48 and matched(cycles,'exact','3')==47
    for suffix,n in [('_stock',22),('',32)]:
        transfer = data('compartment_switch_distinct_pair_2'+suffix)
        assert len(transfer)==32 and matched(transfer,'result')==n
        for r in transfer:
            if r['result']=='ok':
                assert r['cpp_states']==r['rust_states']
                assert matched([r],'counts_diff xyz_diff rng_diff','-')==1
                assert matched([r],'native from_cpp to_cpp rs_obs cpp_obs native_obs import_obs return_obs','1')==1
    print('Rigid imports',matched(rows,'from_cpp','1'),'/ 384, 29/32 surface histories, reference differences retained')


def extensions(folder):
    final = folder.name == '9gc'
    controls = read(reports/'9ga/controls'/('final.tsv' if final else 'extended.tsv'))
    assert len(controls) == len({r['test'] for r in controls}) == (57 if final else 31)
    tables = {(r['test'], r['file']): r for r in read(folder/'tables.tsv')}
    outcomes = {r['test']: r for r in read(folder/'outcomes.tsv')}
    if final:
        plane = tables['physics_controls', 'plane-grid.tsv']
        assert plane['lines'] == '1057'
        assert plane['sha256'] == digest(reports/'9hq/plane-grid.tsv')
    # The first serial transfer grid on e3ef775 stopped after the
    # header. Preserve it and identify the replacement driver explicitly.
    transfer = 'compartment_rates_transfer'
    if folder.name == '9gb':
        assert outcomes[transfer]['job'] == '318702' and outcomes[transfer]['scheduler'] == '1'
        assert tables[transfer, 'compartment_rates.tsv']['lines'] == '1'
        assert len(outcomes) == 242
        drivers = {r['test']: r['job'] for r in read(folder/'queue.tsv')
                   if 'DRIVER=0daffad8d4c5d1776691db1b5de88f449d7092af' in r['variables']}
        assert drivers == {transfer+'_retry': '318808',
                           'point_workers_rigid_rates_pair_driver': '318811',
                           'point_workers_rigid_rates_transfer_driver': '318814'}
        for name in drivers:
            assert outcomes[name]['scheduler'] == '0'
            if name.endswith('_driver'):
                original = name.removesuffix('_driver')
                assert tables[name, 'rate_workers.tsv']['sha256'] == tables[original, 'rate_workers.tsv']['sha256']
    for previous in controls:
        test = previous['test']
        if folder.name == '9gb' and test == transfer:
            test += '_retry'
        current = tables[test, previous['file']]
        assert current['job'] == outcomes[test]['job']
        assert outcomes[test]['scheduler'] == previous['exit'], test
        assert current['lines'] == previous['lines'], test
        assert current['sha256'] == previous['sha256'], (test, previous['job'], current['job'])
    print(len(controls), 'extended tables match the targeted jobs,',
          'including the #237 correction' if final else 'including the #237 failure')


def threads(folder, rev, rayon):
    path = folder/'threads'
    proof = (path/'evidence.sha256').read_text()
    assert proof == ''.join(digest(p)+'  '+p.name+'\n' for p in sorted(path.iterdir())
                            if p.name != 'evidence.sha256')
    runs = read(path/'queue.tsv')
    receipts = read(path/'receipts.tsv')
    assert len(receipts) == len(runs) == 3
    assert [r['test'] for r in runs] == ['thread_build', 'threads', 'thread_results']
    build, benchmark, _ = [row['job']+'.bcm11' for row in runs]
    for row, receipt in zip(runs, receipts):
        assert all(row[k] == receipt[k] for k in ('job', 'test', 'queue'))
        assert receipt['state'] == 'F' and receipt['exit'] == '0'
        args = dict(item.split('=', 1) for item in row['variables'].split(','))
        if folder.name == '9gc':
            assert args['DRIVER'] == rev
        text = (path/(row['test']+'.log.txt')).read_text().splitlines()
        assert args['REVISION'] == rev and 'Testing '+rev in text
        assert 'Driver '+args['DRIVER'] in text and text[-1] == 'exit=0'
        if row['test'] == 'threads':
            assert args['RAYON_JOB'] == rayon.name and args['BUILD_JOB'] == build
            assert args['MAX_THREADS'] == receipt['cores'] == '64'
            assert 'Restart comparisons passed' in text
            assert any(s.startswith('available CPUs ') and int(s.split()[-1]) >= 64 for s in text)
        if row['test'] == 'thread_results':
            assert args['THREAD_JOB'] == benchmark and args['MAX_THREADS'] == '64'
    subprocess.run([sys.executable, '-B', reports/'8c938223ce1d/check_threads.py', path, '64'], check=True)
    chains(folder, rev, rayon.name, benchmark)


def chains(folder, rev, rayon, benchmark):
    path = folder/'chains'
    proof = (path/'evidence.sha256').read_text()
    assert proof == ''.join(digest(p)+'  '+p.name+'\n' for p in sorted(path.iterdir())
                            if p.name != 'evidence.sha256')
    run, = read(path/'queue.tsv')
    receipt, = read(path/'receipts.tsv')
    assert all(run[key] == receipt[key] for key in ('test','job','queue'))
    assert run['test'] == 'thread_chain' and run['script'] == 'rust/pbs/thread_chain.pbs'
    assert (receipt['state'],receipt['exit'],receipt['cores']) == ('F','0','64')
    args = dict(v.split('=',1) for v in run['variables'].split(','))
    assert (args['REVISION'],args['RAYON_JOB'],args['THREAD_JOB']) == (rev,rayon,benchmark)
    if folder.name == '9gc':
        assert args['DRIVER'] == rev
    log = (path/'job.log.txt').read_text().splitlines()
    assert log[:2] == ['Testing '+rev, 'Driver '+args['DRIVER']]
    assert 'Inputs '+rayon+' '+benchmark in log and log[-1]=='exit=0'
    assert any(line.startswith('Available CPUs ') and int(line.split()[-1]) >= 64 for line in log)
    subprocess.run([sys.executable, '-B', reports.parent/'pbs/thread_chain.py', path, folder/'threads'], check=True)


def check(folder, review_release=False):
    checksums(folder)
    rev, paths = jobs(Path('.'),folder)
    print(folder.name, rev)
    if folder.name == '9gc':
        import candidate
        candidate.verify(read(folder/'queue.tsv'), read(folder/'receipts.tsv'), rev)
    serial(folder,paths,rev,review_release)
    parallel(folder)
    accounting(folder)
    comparisons(folder)
    if folder.name in ('9gb', '9gc'):
        extensions(folder)
        threads(folder, rev, paths['rayon'])


if __name__=='__main__':
    review = sys.argv[2:] == ['--review-release']
    if not __debug__ or (len(sys.argv)>2 and not review):
        raise SystemExit('use check.py [rust/reports/STAGE [--review-release]]')
    check(Path(sys.argv[1]).resolve() if len(sys.argv)>=2 else reports/'9ga', review)
