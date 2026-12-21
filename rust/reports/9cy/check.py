"""Check the independent identity evidence with or without the original PBS tree."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
revision = 'e72f9ea301c96ba6a15928efeff72496864d7260'
driver = '7b6875059434d44a680b4964c3bd2d299ba35007'
cases = 'source sink switch bind macro coupled child contact release homo parent'.split()
cases += ['labeled-'+v for v in 'bind source sink coupled child switch'.split()]
ends = {'growth': 10, 'reuse': 7, 'zero': 10, 'empty': 7}


def table(name, width):
    with (here/(name+'.tsv')).open() as f:
        rows = list(csv.reader(f, delimiter='\t'))
    assert all(len(r) == width for r in rows)
    return rows[1:]


def check():
    expected = {(case, '0', 'fresh') for case in cases}
    expected.update((case, split, op) for case in cases for split in ('1', '4', '8')
                    for op in ('outgoing', 'back', 'reload', 'incoming'))
    exchange = table('exchange', 12)
    variations = Counter()
    for case, step, op, status, xyz, rng, counts, tables, native, kind, n, delta in exchange:
        expected.remove((case, step, op))
        assert status == '0' and (xyz, rng, counts, tables) == ('same',)*4
        variations[kind] += 1
        if op in ('fresh', 'outgoing'):
            assert (native, kind, n, delta) == ('-',)*4
        elif kind == 'exact':
            assert (native, n, delta) == ('same', '0', '0')
        else:
            assert op in ('back', 'incoming') and native == 'diff'
            assert int(n) > 0 and 0 < float(delta) < 1e-12
            legacy = op == 'incoming' and step == '8' and case in ('sink', 'labeled-sink')
            assert kind == ('legacy-ids' if legacy else 'coordinates')
    assert not expected and len(exchange) == 221
    assert variations == {'-': 68, 'exact': 71, 'coordinates': 80, 'legacy-ids': 2}
    assert max(float(r[-1]) for r in exchange if r[-1] != '-') == 1.4210854715202004e-14
    for filename, effect in [('old-peer', 'diff'), ('independent', 'same')]:
        required = {(case, str(t), str(end)) for case, end in ends.items() for t in range(1, end)}
        for case, split, last, *data in table(filename, 10):
            required.remove((case, split, last))
            assert data == ['0', effect, 'same', 'same', '0', 'same', 'same']
        assert not required
    needed = {(case, t, s) for case, end in ends.items()
              for t in range(1, end) for s in range(t+1, end+1)}
    traces = table('identities', 10)
    unique = {}
    for case, split, step, live, cursor, order, ids, rng, rx, state in traces:
        needed.remove((case, int(split), int(step)))
        assert order == str(int(case in ('growth', 'reuse')))
        assert ids == rng == 'same' and int(cursor) >= int(live)
        assert all(re.fullmatch('[0-9a-f]{64}', x) for x in (rx, state))
        assert unique.setdefault((case, step), (rx, state)) == (rx, state)
        if case == 'empty':
            assert (live, cursor) == (str(int(step == '3')), '1' if step == '2' else '2')
        if case == 'zero':
            assert live == cursor == '25'
    assert not needed and len(traces) == 132 and len(unique) == 30
    return traces


def original(root, traces):
    def job(n, rev=revision):
        path = root/f'{n}.bcm11'
        lines = (path/'job.log').read_text().splitlines()
        assert lines[-1] == 'exit=0' and 'Testing '+rev in lines, n
        return path

    old = job(317142, '50311f7afdcc48bef978c4ad8303aab3f251064e')
    assert (old/'cpp').read_bytes() == (old/'peer').read_bytes()
    assert (old/'independent.tsv').read_bytes() == (here/'old-peer.tsv').read_bytes()
    controls = job(317144)
    for name in ('models', 'forms', 'compare', 'frames'):
        f = name+'.tsv'
        assert (controls/f).read_bytes() == (here.parent/'9cw'/f).read_bytes()
    source = job(317146)
    log = (source/'job.log').read_text().splitlines()
    assert 'Driver '+driver in log and 'GUI job 317144.bcm11' in log
    assert (source/'cpp').read_bytes() != (source/'peer').read_bytes()
    for filename in ('nerdss.cpp', 'serial_ids.hpp', 'unchanged', 'build', 'mpi-build'):
        message = 'Compiling EXEs/nerdss'+('_mpi' if filename == 'mpi-build' else '')+'.cpp'
        assert (message in (source/(filename+'.log')).read_text()) == (filename != 'unchanged')
    for name in ('identities.tsv', 'exchange.tsv', 'independent.tsv'):
        assert (source/name).read_bytes() == (here/name).read_bytes()
    for case, split, step, live, cursor, order, _, _, rx, rng in traces:
        path = source/('independent-'+case)
        for key in ('direct', 'cpp-'+split):
            folder = path/key/'RESTARTS'
            record = (folder/f'restart{step}.dat').read_bytes()
            tail, = [r.split(b' RX1 ')[1] for r in record.splitlines() if b' RX1 ' in r]
            assert sha256(tail).hexdigest() == rx
            assert sha256((folder/f'rng_state{step}').read_bytes()).hexdigest() == rng
            assert tail.decode().split()[1:4] == [step, cursor, live]
            assert (b' RO1 ' in tail) == (order == '1')
    functional = (job(317145)/'job.log').read_text()
    assert sum(map(int, re.findall(r'^test result: ok\. (\d+) passed', functional, re.M))) == 489
    assert (job(317147)/'passed.txt').read_bytes() == (here.parent/'9cs/passed.txt').read_bytes()
    assert 'Offline serial build and native continuation passed' in (job(317148)/'job.log').read_text()


if __name__ == '__main__':
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    traces = check()
    if len(sys.argv) == 2:
        original(Path(sys.argv[1]), traces)
    print('221 GUI rows, 30 split runs, 132 RX1 and GSL comparisons')
