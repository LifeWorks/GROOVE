"""Run ordered native continuations or compare MPI segments against them."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import sys

base = Path.cwd()
bin_dir, *sources = map(Path, sys.argv[1:])
obs = 'observables_time.dat'
cn = 'copy_numbers_time.dat'
tr = 'transition_matrix_time.dat'
rst = 'restart.rsdat'


def all_files(folder):
    return {f.relative_to(folder): f.read_bytes() for f in folder.rglob('*') if f.is_file()}


def table(folder, name):
    with (folder/name).open() as f:
        return list(csv.reader(f))


def signature(folder):
    return sha256((folder/rst).read_bytes()).hexdigest()


def inputs(src, dst):
    dst.mkdir()
    for name in ('A.mol', 'B.mol', 'parms.inp', 'initial.txt'):
        if (src/name).exists():
            shutil.copy(src/name, dst/name)
    extra = (base/'source/rust/tests/fixtures/gui/state/B.mol').read_text()
    for name in ('C', 'D'):
        (dst/f'{name}.mol').write_text(extra.replace('Name = B', 'Name = '+name))


def updates(files):
    return [s for file in files for s in ['-a', file+'.inp']]


def command(folder, label, initial, edits, end):
    with (folder/(label+'.log')).open('w') as log:
        subprocess.run([bin_dir/'nerdss-rs', '-f', 'parms.inp', *initial, *updates(edits),
                        '--until', str(end), '--out', label], cwd=folder,
                       stdout=log, stderr=log, timeout=30, check=True)
    return folder/label


def rates(kind, on, off):
    return (f'start reactions\nA(s)+{kind}(s~U)<->A(s)+{kind}(s~P)\n'
            f'onRate3Dka={on}\noffRatekb={off}\nend reactions\n')


def additional(kind, label, one_way=False):
    rule = rates(kind, '988.19', '99.15')
    if one_way:
        rule = rule.replace('<->', '->').replace('offRatekb=99.15\n', '')
    return (f'start molecules\n{kind} : 2 (s~U)\nend molecules\n'
            +rule.replace('end reactions', f'observeLabel={label}\nsigma=2\nend reactions'))


def prepare(folder):
    files = {
        'addC': additional('C', 'net'),
        'addD': additional('D', 'other', True),
        'editC': rates('C', '225', '150'),
        'editB': rates('B', '200', '300'),
        'off': rates('B', '988.19', '0'),
        'editPair': ('start reactions\nA(s)+B(s)<->A(s!1).B(s!1)\n'
                     'onRate3Dka=350\noffRatekb=300\nend reactions\n'),
        'interval': 'start parameters\ntransitionWrite=2\nend parameters\n',
    }
    for key, text in files.items():
        (folder/f'{key}.inp').write_text(text)


def compare_state(a, b):
    # A different final coordinate bit can propagate into a later
    # encounter. Compare centers and the two floating history fields,
    # preserving the complete channel, endpoint and clock records.
    x, y = [(f/rst).read_text().splitlines() for f in (a, b)]
    assert x[0].split()[:2] == y[0].split()[:2] and x[1:3] == y[1:3]
    count = int(x[1].split()[2])
    assert len(x) == len(y)
    version = int(x[0].split()[1])
    assert version in (31,35)
    offset = 3 + count + int(x[1].split()[5]) + int(version==35)
    assert x[3+count:offset+1] == y[3+count:offset+1]
    stop = offset + 1 + int(x[offset])
    assert x[stop:] == y[stop:]
    err = 0.
    for first, last, col in [(3,3+count,2), (offset+1,stop,3)]:
        for i in range(first,last):
            s,t = x[i].split(),y[i].split()
            assert len(s) == len(t) and s[:col]+s[5:] == t[:col]+t[5:]
            for u,v in zip(s[col:5],t[col:5]):
                delta = abs(float(u)-float(v))
                assert delta <= 1e-13, (a,b,i,u,v)
                err = max(delta,err)
    for name in [obs, cn, tr, 'final_coords.xyz', 'bound_pair_time.dat', 'trajectory.xyz']:
        assert (a/name).read_bytes() == (b/name).read_bytes(), (a,b,name)
    return err


def native(folder, parent, edits, start, initial_p, incoming=None, unchanged=False):
    middle = (start+10)//2
    source = ['-r', parent/rst]
    full = command(folder, 'full', source, edits, 10)
    first = command(folder, 'first', source, edits, middle)
    last = command(folder, 'last', ['-r', first/rst], edits, 10)
    assert signature(full) == signature(last)
    assert (full/'final_coords.xyz').read_bytes() == (last/'final_coords.xyz').read_bytes()
    origin = parent
    for i in range(1, len(edits)+1):
        origin = command(folder, f'edit-{i}', ['-r', origin/rst], edits[:i], start)
    staged = command(folder, 'staged', ['-r', origin/rst], edits, 10)
    assert all_files(full) == all_files(staged)
    high = '-'
    if incoming:
        other = command(folder, 'import', incoming, edits, 10)
        high = format(compare_state(full, other), '.17g')
        # Original C++ -> native -> add must equal the direct add on import.
        converted = command(folder, 'converted', incoming, [], start)
        via = command(folder, 'converted-add', ['-r', converted/rst], edits, 10)
        assert all_files(other) == all_files(via)
    if unchanged:
        ordinary = command(folder, 'unchanged', source, [], 10)
        a,b = all_files(full),all_files(ordinary)
        del a[Path(rst)], b[Path(rst)]
        assert a == b
    period = 2 if 'interval' in edits else 5
    times = [int(round(float(r[6:])*1e7)) for r in (full/tr).read_text().splitlines() if r.startswith('time: ')]
    assert times == [i for i in range(start, 11) if i in (start,10) or i%period == 0]
    header, *counts = table(full, cn)
    columns, *values = table(full, obs)
    assert len(counts) == len(values) == 11-start
    for i, (count, observed) in enumerate(zip(counts, values), start):
        state = dict(zip(header[1:], map(int, count[1:])))
        labels = dict(zip(columns[1:], map(int, observed[1:])))
        assert observed[0] == count[0] and round(float(observed[0])*1e7) == i
        net = state.get('B(s~P)', 0) + state.get('C(s~P)', 0) - initial_p
        expected = {'net': net}
        if 'addD' in edits:
            expected['other'] = state['D(s~P)']
        assert labels == expected, (folder, count, observed, expected)
    for name in (cn, obs):
        assert table(full,name) == table(first,name)+table(last,name)[2:]
    version = (full/rst).read_text().split()[1]
    assert version == ('35' if set(edits) & {'editC','editB','editPair','off'} else '31')
    return [folder.name, start, middle, '+'.join(edits), version, high, len(values), len(times),
            len(all_files(full)), signature(first), signature(full)]


def cases():
    exchange, contacts = sources
    for model in ['bind', 'macro']:
        source = exchange/('model-'+model)
        for start in (1, 4, 8):
            incoming = ['--import-cpp', source/f'RESTARTS/restart{start}.dat',
                        '--cpp-rng', source/f'RESTARTS/rng_state{start}']
            for code, edits in [('add', ['addC']), ('rate-first', ['editPair', 'addC']),
                                ('add-first', ['addC','editPair','interval']),
                                ('two', ['addC','editC','addD','interval'])]:
                folder = base/f'{model}-{start}-{code}'
                inputs(source, folder)
                prepare(folder)
                parent = command(folder, 'parent', ['-s', '207'], [], start)
                assert signature(parent) == signature(source/f'first-{start}')
                yield native(folder,parent,edits,start,0,incoming)
    for shape in ('box','sphere'):
        for kind in ('reverse','back','zero-back','equal-back'):
            for seed in range(1,5):
                source = contacts/f'{shape}-{kind}-{seed}'
                variants = [('undo', ['editB','original']), ('live',['editB']), ('off',['off'])]
                variants.append(('reopen',['off','original']))
                if shape == 'box':
                    variants.extend([
                        ('reopen-extra',['addC','off','original','addD','interval']),
                        ('reopen-before',['off','original','addC','editB']),
                        ('extra',['editB','addC','editC','addD','interval']),
                        ('after',['addC','off']),
                        ('last',['addC','editC','addD','off']),
                        ('between',['editB','addC','off','addD','interval']),
                        ('before',['off','addC','editC','interval']),
                    ])
                for code, edits in variants:
                    folder = base/(source.name+'-'+code)
                    inputs(source,folder)
                    prepare(folder)
                    off, = re.findall(r'offRatekb = (\S+)', (folder/'parms.inp').read_text())
                    (folder/'original.inp').write_text(rates('B','988.19',off))
                    parent = command(folder,'parent',['-s',str(seed),'-c','initial.txt'],[],1)
                    assert table(parent,obs) == table(source/'full',obs)[:3]
                    yield native(folder,parent,edits,1,int(kind!='reverse'),unchanged=(code=='undo'))


def parallel():
    source, = sources
    with (source/'edits.tsv').open() as f:
        recorded = list(csv.DictReader(f, delimiter='\t'))
    assert len(recorded) == 264
    for row in recorded:
        folder = source/row['case']
        edits = row['edits'].split('+')
        for label, ranks, threads in [('full',4,1), ('first',4,1), ('last',2,2)]:
            name = folder.name+'-'+label
            binary = bin_dir/('nerdss-rs-mpi' if threads == 1 else 'nerdss-rs-hybrid')
            parent = base/(folder.name+'-first') if label == 'last' else folder/'parent'
            until = row['middle'] if label == 'first' else '10'
            options = [] if label == 'full' else ['--local-contacts']
            env = dict(os.environ, NERDSS_MPI_CONTACTS='0' if label == 'full' else '4',
                       RAYON_NUM_THREADS=str(threads))
            args = ['mpiexec', '--host', socket.gethostname()+':4', '--bind-to', 'none', '--mca',
                    'pml','ob1','--mca','btl',"self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),'-np',str(ranks),'-x','NERDSS_MPI_CONTACTS',
                    '-x','NERDSS_MPI_BLOCKS','-x','RAYON_NUM_THREADS',binary,'-f',folder/'parms.inp',
                    '-r', parent/rst, *updates([str(folder/key) for key in edits]), *options,
                    '--until',until,'--out',base/name]
            with (base/(name+'.log')).open('w') as log:
                subprocess.run(args, env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=log,
                               timeout=60, check=True)
            actual = all_files(base/name)
            assert actual == all_files(folder/label), name
            yield [folder.name, label, ranks, threads, len(actual), signature(base/name)]


if __name__ == '__main__':
    if not __debug__ or len(sources) not in (1,2):
        raise SystemExit('supply the serial job or both input jobs')
    if len(sources) == 2:
        name, generate, count = 'edits', cases, 264
        columns = 'case start middle edits version max_delta samples tables files first_sha full_sha'
    else:
        name, generate, count = 'parallel', parallel, 792
        columns = 'case part ranks threads files restart_sha256'
    with (base/(name+'.tsv')).open('w') as f:
        writer = csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(columns.split())
        n = 0
        for n, entry in enumerate(generate(),1):
            writer.writerow(entry)
            f.flush()
            if n%16 == 0:
                print(n, entry[0])
        assert n == count
