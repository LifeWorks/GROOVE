"""Exercise signed creation and removal counts from fresh, native and serial files."""
import csv
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys

exe, ref, mode = sys.argv[1:]
ref = Path(ref)
root = Path.cwd()
obs = 'observables_time.dat'
cn = 'copy_numbers_time.dat'
rst = 'restart.rsdat'
assert mode in ('check','probe') and __debug__


def table(folder, name):
    with (folder/name).open() as f:
        return list(csv.reader(f))


def run(folder, label, cmd):
    with (folder/(label+'.log')).open('w') as f:
        return subprocess.run(cmd, cwd=folder, timeout=30, stdout=f, stderr=f).returncode


def equal(a,b):
    return 'same' if a == b else 'diff'


def fresh(folder, name):
    rows = table(folder,name)
    assert rows[-1] == rows[-2]
    return rows[:-1]


def variation(a, b):
    # Original serial checkpoints have neither RX1 nor RO1. Compare
    # slot contents, RNG words, cumulative labels and the order used by
    # the sampler for each removable type, even if IDs were reassigned.
    left, right = [(path/rst).read_text().splitlines() for path in (a,b)]
    if left == right:
        return ['exact','0']
    x, y = left[1].split(), right[1].split()
    assert x[:4]+x[5:] == y[:4]+y[5:] and left[2] == right[2]
    n = int(x[2])
    differences = set()
    if x[4] != y[4]:
        differences.add('ids')
    err = 0.
    kinds = []
    for i in range(3,3+n):
        p,q = left[i].split(),right[i].split()
        assert p[1] == q[1] and p[5:] == q[5:]
        kinds.append(p[1])
        if p[0]!=q[0]:
            differences.add('ids')
        for v,w in zip(p[2:5],q[2:5]):
            if v!=w:
                differences.add('centers')
                delta = abs(float(v)-float(w))
                assert delta <= 1e-11, (a,b,i,v,w)
                err = max(err,delta)
    def state(rows):
        if rows[0].startswith('NERDSS-RS 37 '):
            return rows[3+n:-1],list(map(int,rows[-1].split()))
        assert rows[0].startswith('NERDSS-RS 36 ')
        return rows[3+n:], list(range(n))
    (labels,order),(other,slots) = state(left),state(right)
    assert labels == other
    if order != slots:
        for kind in set(kinds):
            assert [i for i in order if kinds[i]==kind] == [i for i in slots if kinds[i]==kind]
        differences.add('order')
    assert differences
    return ['+'.join(sorted(differences)), format(err,'.17g')]


def compare(row):
    name, seed, end = row['case'], row['seed'], int(row['end'])
    src = ref/name
    case = root/name
    case.mkdir()
    for file in [src/'parms.inp', *src.glob('*.mol')]:
        shutil.copy(file,case)
    rust = [exe, '-f', 'parms.inp']
    initial = ['-s',seed]
    for label, opts in [('full', initial),('first',initial+['--until','4']),
                        ('last',['-r','first/restart.rsdat']),('export',initial+['--export-cpp'])]:
        assert run(case,label,[*rust,*opts,'--out',label]) == 0, (name,label)
    full,first,last,export = [case/d for d in ('full','first','last','export')]
    assert (full/rst).read_bytes() == (last/rst).read_bytes() == (export/rst).read_bytes()
    observed = fresh(src/'DATA',obs)
    counts = fresh(src/'DATA',cn)
    signs = sum(int(v)<0 for sample in observed[1:] for v in sample[1:])
    assert observed[0][1:] == row['labels'].split(',')
    assert len(observed) == end+1+int(len(observed[0])==2)
    serial = [equal(table(full,obs),observed), equal(table(full,cn),counts),
              equal((full/'final_coords.xyz').read_bytes(), (src/'DATA/final_coords.xyz').read_bytes())]
    for what in (obs,cn):
        assert table(full,what) == table(first,what)+table(last,what)[2:]
    def stream(folder,i):
        return (folder/'RESTARTS'/f'rng_state{i}').read_bytes()[:4996]
    serial.append(equal([stream(src,i) for i in range(1,end+1)], [stream(export,i) for i in range(1,end+1)]))
    for split in sorted(set((1,4,end-1))):
        before = export/'RESTARTS'
        peer = case/f'peer-{split}'
        peer.mkdir()
        shutil.copy(before/f'restart{split}.dat',peer/'restart.dat')
        shutil.copy(before/f'rng_state{split}',peer/'rng_state')
        code = run(peer,'back',[ref/'peer','-r','restart.dat','-s',seed])
        back = ['-']*3
        if not code:
            actual = table(peer/'DATA',obs)
            expected = observed[-(end-split):]
            back = [equal(actual,expected) if actual != expected+[expected[-1]] else 'same',
                    equal(stream(peer,end),stream(export,end)),
                    equal(fresh(peer/'DATA',cn),[counts[0],*counts[split+1:]])]
        paths = []
        for label, source in [('reload',export),('incoming',src)]:
            tag = f'{label}-{split}'
            old = source/'RESTARTS'
            rc = run(case,tag,[*rust, '--import-cpp', old/f'restart{split}.dat',
                               '--cpp-rng', old/f'rng_state{split}', '--out',tag])
            data = case/tag
            entry = [rc, '-', '-', '-', '-']
            if not rc:
                entry[1:] = [equal(table(data,obs),[observed[0],*observed[-(end-split+1):]]),
                             equal(table(data,cn),[counts[0],*counts[split+1:]]),
                             equal(stream(data,end),stream(export,end)),
                             equal((data/rst).read_bytes(),(full/rst).read_bytes())]
            paths.extend(entry)
        changes = variation(full,case/f'incoming-{split}') if paths[5] == 0 else ['failed','-']
        details = [name,split,end,*paths,code,*back,*changes]
        comparison.writerow(details)
        records.append(details)
    return [name,seed,end,signs,*serial, (first/rst).read_text().split()[1],
            (full/rst).read_text().split()[1],hashlib.sha256((full/rst).read_bytes()).hexdigest()]


records = []
with (ref/'reference.tsv').open() as src, Path('population.tsv').open('w') as out, Path('exchange.tsv').open('w') as data:
    comparison = csv.writer(data, delimiter='\t',lineterminator='\n')
    comparison.writerow('case step end reload labels counts rng state incoming cpp_labels cpp_counts cpp_rng cpp_state return back_labels back_rng back_counts variation max_delta'.split())
    writer = csv.writer(out,delimiter='\t',lineterminator='\n')
    writer.writerow('case seed end negative labels counts xyz rng first last restart_sha256'.split())
    rows = []
    for row in csv.DictReader(src,delimiter='\t'):
        result = compare(row)
        rows.append(result)
        writer.writerow(result)
        out.flush()
        data.flush()
    assert len(rows)==44 and len(records)==132
if mode=='check':
    for row in rows:
        assert row[4:8]==['same']*4, row
    for row in records:
        assert row[3:8]==[0]+['same']*4 and row[8:12]==[0]+['same']*3 and row[13:17]==[0]+['same']*3, row
