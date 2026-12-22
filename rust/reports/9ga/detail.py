"""Index the PBS results, including partial tables, and replay a short checkpoint."""
from collections import Counter
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from measure import digest, jobs, read, reports, save


def checkpoint(paths, out):
    trial = 'trimer/parm_autodiff_hetTri.inp'
    prev = read(reports/'9cr/rayon.tsv')
    now = read(out/'rayon.tsv')
    assert len(prev) == len(now) == 75
    model = paths['rayon']/'source/sample_inputs/VALIDATE_SUITE'/trial
    control = paths['history_compare_join']
    log = (control/'job.log').read_text().splitlines()
    sequence = []
    for label, rev, table in [
        ('parent', '1f8ce4e5fe419baa69421bf1f1f5d998f1ec3546', prev),
        ('changed', '3e958356a992cd8650f1a5c4f965477206dd070e', now),
    ]:
        assert label+' '+rev in log
        exe = control/label/'release/nerdss-rs'
        with tempfile.TemporaryDirectory() as work:
            cmd = [exe, '-f', model, '-s', '123', '--until', '10', '--out', Path(work)/'result']
            subprocess.run(cmd, check=True, timeout=60)
            snapshot = digest(Path(work)/'result/restart.rsdat')
        hits = [r for r in table if r['input'] == trial]
        assert [r['threads'] for r in hits] == ['1','2','4']
        sequence.append([trial,123,10,label,rev,digest(exe),snapshot,hits[0]['sha256']])
        print(label, snapshot, 'matches', sum(r['sha256']==snapshot for r in hits), 'of three workers')
    save(out/'rayon_history.tsv','input seed step point revision binary snapshot observed',sequence)


def reference_tables(paths, out):
    """Preserve original and diagnostic decisions for every known nonzero test."""
    selected = [
        'surface_rates','surface_rates_reference','surface_prefix','surface_prefix_reference',
        'surface_cycles_threshold','surface_cluster_plain','surface_cluster_reference',
        'surface_timeline','surface_timeline_surface','surface_timeline_center','surface_timeline_both',
        'compartment_switch_distinct_pair_2','compartment_switch_distinct_pair_2_stock',
    ]
    for name in selected:
        p, = paths['site_switch_'+name].glob('*.tsv')
        shutil.copyfile(p, out/(name+'.tsv'))
    # An incomplete full replay contributes only complete cases. A complete
    # overlap with a group job must agree on every column, including digests.
    contacts = {}
    for test, folder in paths.items():
        if test.startswith('site_switch_surface_contacts_'):
            for row in read(folder/'surface_contacts.tsv'):
                key = tuple(row[k] for k in ('boundary','dx','seed'))
                assert contacts.setdefault(key,row)==row, (key,test)
    assert len(contacts)==32
    keys = ' '.join(next(iter(contacts.values())))
    save(out/'contacts.tsv', keys, [r.values() for r in contacts.values()])
    bodies = []
    for group in ('bulk','dual','anchor'):
        for style in ('distinct','shared','plain'):
            name = 'body_'+group+'_'+style
            folder = paths.get(name+'_retry',paths[name])
            for row in read(folder/'body.tsv'):
                assert row['style']==style
                bodies.append([folder.name,*row.values()])
    save(out/'bodies.tsv', 'job '+' '.join(row), bodies)


def capture(root, out):
    rev, paths = jobs(root, out)
    queue, receipts = [read(out/name) for name in ['queue.tsv','receipts.tsv']]
    assert len(queue) == len(receipts)
    status, tables, stats = [], [], []
    for entry, receipt in zip(queue, receipts):
        name = entry['test']
        assert all(entry[k]==receipt[k] for k in ('job','test','queue'))
        assert receipt['state']=='F' and receipt['ended']!='-', receipt
        folder = paths[name]
        rawlog = folder/'job.log'
        lines = rawlog.read_text(errors='replace').splitlines()
        assert any(rev in s for s in lines[:30]), name
        code = lines[-1][5:] if lines[-1].startswith('exit=') else '-'
        if code!=receipt['exit']:
            print('Check scheduler and shell', name, receipt['exit'], code)
        count = sum(int(m[1]) for s in lines if (m:=re.match(r'test result: ok\. (\d+) passed',s)))
        manifest = folder/'manifest.sha256'
        files = sorted(folder.glob('*.tsv'))
        status.append([entry['job'],name,receipt['exit'],code,count,len(files),
                       digest(rawlog),digest(manifest) if manifest.is_file() else '-'])
        for p in files:
            with p.open('rb') as f:
                lines = sum(1 for _ in f)
            tables.append([entry['job'],name,p.name,p.stat().st_size,lines,digest(p)])
            if p.name.startswith('interval') and lines>0:
                items = read(p)
                passed = Counter(r.get('pass','-') for r in items)
                stats.append([entry['job'],name,p.name,len(items),passed['1'],passed['0'],passed['-']])
    save(out/'outcomes.tsv','job test scheduler shell tests tables log_sha256 manifest_sha256',status)
    save(out/'tables.tsv','job test file bytes lines sha256',tables)
    save(out/'statistics.tsv','job test file rows pass fail other',stats)
    for key in ['domain_planes','domain_lateral','domain_physics']:
        shutil.copyfile(paths[key]/'intervals.tsv',out/(key+'.tsv'))
    print('Jobs',Counter(r[2] for r in status),'tables',len(tables),'interval files',len(stats))
    reference_tables(paths,out)
    checkpoint(paths,out)


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use detail.py target/pbs OUTPUT')
    capture(*[Path(k).resolve() for k in sys.argv[1:]])
