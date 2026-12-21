"""Independently replay contact proposals, selection, signed labels and shards."""
from collections import Counter
import csv
import math
from pathlib import Path
import struct
import subprocess
import sys
from domain_states import clock, layouts, seeds, sha, tables
from domain_coupled import frames

cases = ('forward', 'reverse', 'mirror', 'arrows', 'bond', 'blocked', 'many', 'separate', 'shared')
dense = {'many', 'separate', 'shared'}
mass = {'A': 2, 'B': 1}
# Checkpoints at regular intervals can miss the step just after a switch.
# Restart early to exercise the previous channel under a changed layout.
layouts = layouts + (
    ('touch','4x1x1',4,1,'-',0,2,0),
    ('continue','1x1x2',2,2,'touch',2,24,4),
)


def setup(case):
    states = [0, 0, 1, 1] if case in dense else [int(case in ('reverse', 'mirror'))]
    kinds = ('BA' if case == 'mirror' else 'AB')
    return states, ''.join(c*len(states) for c in kinds)


def prepare(root, base):
    folder = root/'input'
    folder.mkdir()
    for name in 'AB':
        data = (base/f'{name}.mol').read_text()
        (folder/f'{name}.mol').write_text(data+f'\nmass={mass[name]}\n')
    for case in cases:
        initial, kinds = setup(case)
        n = len(initial)
        y = [-2.25, -.75, .75, 2.25] if case in dense else [0]
        xyz = [((-1 if c == 'A' else 1)*(.505 if n == 1 else .5), y[i % n], 0)
               for i,c in enumerate(kinds)]
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {kind} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
            for i, (kind, (x,y,z)) in enumerate(zip(kinds,xyz))))
        counts = ','.join(f'{initial.count(i)}(x~{key})' for i,key in enumerate('LH') if i in initial)
        lines = [f'A:{counts}', f'B:{n}']
        if case == 'mirror':
            lines.reverse()
        text = f'''start parameters
    nItr=25
    timeStep=0.1
    timeWrite=1
    trajWrite=1
    restartWrite=8
    assocDissocWrite=true
    bondedComplexWrite=4
end parameters
start boundaries
    WaterBox=[40,40,40]
end boundaries
start molecules
    {lines[0]}
    {lines[1]}
end molecules
start reactions
'''
        if case in ('bond','blocked'):
            text += f'''    B(x) + A(x~L) -> B(x) + A(x~H)
    onRate3Dka=250
    sigma=1
    observeLabel=edits

    A(x~H) + B(x) <-> A(x~H!1).B(x!1)
    onRate3Dka=190
    offRatekb=1e10
    sigma={2 if case == 'blocked' else 1}
    observeLabel=pairs
'''
        elif case in ('arrows','separate','shared'):
            text += f'''    A(x~L) + B(x) -> A(x~H) + B(x)
    onRate3Dka=250
    sigma=1
    observeLabel={'both' if case == 'shared' else 'up'}

    B(x) + A(x~H) -> B(x) + A(x~L)
    onRate3Dka=190
    sigma=1
    observeLabel={'both' if case == 'shared' else 'down'}
'''
        else:
            text += '''    B(x) + A(x~L) <-> B(x) + A(x~H)
    onRate3Dka=250
    offRatekb=190
    sigma=1
    observeLabel=net
'''
        (folder/f'{case}.inp').write_text(text+'end reactions\n')
    (folder/'layouts').write_text(''.join(' '.join(map(str,row))+'\n' for row in layouts))
    for name, values in [('variants', cases), ('seeds', seeds)]:
        (folder/name).write_text(''.join(f'{v}\n' for v in values))


def key(seed, t, a, b):
    mask = (1 << 64)-1
    step = 0x9e3779b97f4a7c15

    def word(x):
        z = (x+step) & mask
        z = ((z ^ (z >> 30))*0xbf58476d1ce4e5b9) & mask
        z = ((z ^ (z >> 27))*0x94d049bb133111eb) & mask
        return z ^ (z >> 31)
    k = seed
    for v in (t,a,b,0):
        k = word(k) ^ v
    return (word(k) >> 11)/2**53, word(k+step)


def erfcx(x):
    return math.exp(x*x)*math.erfc(x)


def encounter(r, state, prev, rate=None):
    # Relative diffusion 10, duration 0.1, sigma 1. Work directly
    # with erfc and the two radial densities at these moderate rates.
    if r >= 1+3*math.sqrt(6):
        return None
    r = max(1., r)
    if rate is None:
        rate = 190 if state else 250
    b = 1 + rate/(40*math.pi)
    y = (r-1)/2
    weight = 1.
    if prev is not None:
        last, weight, probability, _ = prev
        x = (last-1)/2
        q = math.sqrt(math.pi)
        irreversible = (1+math.exp(-4*x*y)*(1-2*q*b*erfcx(x+y+b)))
        integral = 1 + (math.exp(-x*x)-math.exp(-(x+1)**2))/(q*last)
        integral += .5*(math.erfc(x+1)-math.erfc(x))
        free = (1-math.exp(-r*last))*(1-probability)/integral
        common = math.exp(-((r-last)/2)**2)/(8*math.pi*q*r*last)
        if common*abs(irreversible-free) >= 1e-10:
            weight *= irreversible/free
    p = weight*(1-1/b)*(math.erfc(y)-math.exp(-y*y)*erfcx(y+b))/r
    assert 0 <= p <= 1
    return r,weight,p,state


def replay(frameset, case, seed):
    initial,kinds = setup(case)
    a = [i for i,k in enumerate(kinds) if k=='A']
    b = [i for i,k in enumerate(kinds) if k=='B']
    assert [frameset[0][i][1] for i in a] == initial
    pairs = case in ('bond','blocked')
    counters = Counter()
    results = {0: (Counter(),{},[],[])}
    for t in range(1,len(frameset)):
        before, current = frameset[t-1], frameset[t]
        history = {}
        votes = {}
        changes = []
        contacts = []
        proposals = 0
        for i in a:
            for j in b:
                if before[i][3] is not None or before[j][3] is not None:
                    if before[i][3] == j:
                        assert current[i][3] is None and current[j][3] is None
                        assert before[i][:3] == current[i][:3] and before[j][:3] == current[j][:3]
                        counters['breaks'] += 1
                        changes.append(f'ITR:{t},BREAK,A,{i},0,B,{j},0')
                    continue
                edge = tuple(sorted((i,j)))
                r = math.dist(before[i][2],before[j][2])
                old = results[t-1][1].get(edge)
                event = encounter(r,before[i][1],old)
                if event is None:
                    continue
                history[edge] = event
                draw, priority = key(seed,t,*edge)
                if draw < event[2]:
                    proposals += 1
                    for endpoint, peer in ((i,j),(j,i)):
                        choice = priority,peer
                        votes[endpoint] = min(votes.get(endpoint,choice),choice)
        chosen = {i:q for i,(_,q) in votes.items() if votes[q][1]==i}
        occupied = {i for i in chosen}
        counters['proposals'] += proposals
        counters['lost'] += proposals - len(chosen)//2
        for i in a:
            state = before[i][1]
            if i not in chosen:
                assert current[i][1] == state and current[i][3] is None
                continue
            j = chosen[i]
            if pairs and state:
                assert current[i][1] == state and current[i][3] == j and current[j][3] == i
                assert abs(math.dist(current[i][2], current[j][2])-1) < 1e-10
                counters['bonds'] += 1
                changes.append(f'ITR:{t},BOND,A,{i},0,B,{j},0')
                continue
            assert current[i][3] is None and current[j][3] is None
            contacts.append((i,j))
            if current[i][1] == state:
                counters['reverted'] += 1
                for k in (i,j):
                    assert current[k] == before[k]
            else:
                assert current[i][1] == 1-state and case != 'blocked'
                counters['down' if state else 'up'] += 1
                x,y = before[i][2],before[j][2]
                u,v = current[i][2],current[j][2]
                assert abs(math.dist(u,v)-1) < 1e-10
                for k in range(3):
                    assert abs(2*u[k]+v[k]-2*x[k]-y[k]) < 1e-10
                    assert abs((v[k]-u[k])*math.dist(x,y)-y[k]+x[k]) < 1e-10
        for edge in list(history):
            i,j = edge
            if (i in occupied or j in occupied) and (chosen.get(i) != j or current[i][3] is not None):
                del history[edge]
        for j in b:
            assert current[j][1] == 0
            if current[j][3] is not None:
                assert chosen.get(j) == current[j][3]
            for i in a:
                if current[i][3] is None and current[j][3] is None:
                    assert math.dist(current[i][2], current[j][2]) >= 1-1e-10
        results[t] = counters.copy(),history,changes,contacts
    return results


def verify_stop(root, t, n, kinds, frame, ref, expected):
    path = root/f'restart-{t}'
    assert (path/'manifest').read_text().startswith('NRDM3 ')
    counts = [0]*len(expected)
    seen, records = set(), set()
    checks = Counter()
    for rank in range(n):
        data = (path/f'rank-{rank}.bin').read_bytes()
        assert data[:5] == b'NRDS\x03'
        offset = 5

        def read(fmt):
            nonlocal offset
            vals = struct.unpack_from('<'+fmt,data,offset)
            offset += struct.calcsize('<'+fmt)
            return vals
        _,step,_,size,owner,cols = read('6Q')
        assert (step,size,owner,cols) == (t,n,rank,len(counts))
        for k,x in enumerate(read('q'*cols)):
            counts[k] += x
            checks['negative'] += int(x < 0)
        while offset < len(data):
            tag,m = read('QQ')
            sourced = m == 0
            if sourced:
                m, = read('Q')
            assert tag == 0 and m in (1,2)
            ids = []
            for _ in range(m):
                i,kind,x,y,z,state = read('QQdddQ')
                assert i not in seen and frame[i][:3] == (kind,state,(x,y,z))
                seen.add(i)
                ids.append(i)
            for i in ids:
                assert frame[i][3] == (None if m==1 else ids[1-ids.index(i)])
            for _ in range(read('Q')[0]):
                j,d,w,state = read('QddQ')
                src = read('Q')[0] if sourced else 0
                i = ids[0]
                edge = i,j
                assert m == 1 and i < j and edge not in records
                records.add(edge)
                dist,weight,_,old = ref[edge]
                assert math.isclose(dist,d,rel_tol=1e-12)
                assert math.isclose(weight,w,rel_tol=1e-9,abs_tol=1e-12), (edge,weight,w)
                assert state == frame[j][1]
                new = frame[i if kinds[i]=='A' else j][1]
                assert src == (old+1 if old != new else 0)
                checks['history'] += 1
                checks['sourced'] += int(src != 0)
        assert offset == len(data)
        checks['shards'] += 1
    assert seen == set(frame) and records == set(ref)
    assert counts == expected, (counts,expected)
    return checks


def labels(case, counters, pair_count):
    a,b = counters['up'],counters['down']
    if case in ('bond','blocked'):
        return ['edits','pairs'], [a,pair_count], [a]
    if case in ('arrows','separate'):
        return ['down','up'], [b,a], [b,a]
    if case == 'shared':
        return ['both'], [a+b], [a+b]
    return ['net'], [a-b], [a-b]


metrics = 'up down reverted proposals lost bonds breaks cross history sourced negative shards'.split()


def inspect(root, reader, case, seed, layout, control):
    label, _, n, _, _, start, last, _ = layout
    initial, kinds = setup(case)
    data, digest = frames(root,reader,n,start,last)
    if control is None:
        control = data, replay(data,case,seed)
    full, trace = control
    assert all(full[t]==frame for t,frame in data.items())
    owner = {}
    proposals = Counter()
    for rank in range(n):
        with (root/f'particles-{rank}.tsv').open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                owner[int(row['step']),int(row['id'])] = rank
        with (root/f'events-{rank}.tsv').open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                proposals[int(row['step'])] += int(row['proposals'])

    def merge(name):
        mode = 'counts' if name == 'copy_numbers' else 'observables'
        return subprocess.check_output([reader,mode,
                                        *(root/f'DATA/{name}_time_{r}.dat' for r in range(n))])
    counts = merge('copy_numbers')
    obs = merge('observables')
    changes = subprocess.check_output([reader,'changes','--ranks',str(n),root])
    rows = tables(counts.decode())
    columns = ['A(x~L)','A(x~H)','B(x)']
    if case == 'mirror':
        columns = [columns[2],*columns[:2]]
    if case in ('bond','blocked'):
        columns.append('A(x~H!1).B(x!1)')
    assert len(rows)==len(data)+1 and rows[0]==['Time (s)',*columns], rows[0]
    observations = [['Time (s)',*labels(case,Counter(),0)[0]]]
    expected = []
    totals = trace[last][0]-trace[start][0]
    for t,frame in data.items():
        counters,history,events,contacts = trace[t]
        free = [0,0,0]
        pairs = 0
        for i,c in enumerate(kinds):
            kind,state,_,partner = frame[i]
            assert kind == int(c!=kinds[0])
            if partner is None:
                free[2 if c=='B' else state] += 1
            elif c=='A':
                pairs += 1
        if case == 'mirror':
            free = [free[2],*free[:2]]
        if case in ('bond','blocked'):
            free.append(pairs)
        stamp,*values = rows[t-start+1]
        assert clock(stamp) == t and list(map(int,values))==free
        names,values,shard = labels(case,counters,pairs)
        if t or len(names)==1:
            observations.append([stamp,*map(str,values)])
        if t > start:
            expected.extend(events)
            totals['cross'] += sum(owner[t-1,i]!=owner[t-1,j] for i,j in contacts)
            assert proposals[t] == counters['proposals']-trace[t-1][0]['proposals']
        if t == last or (t>start and t%8 == 0):
            totals.update(verify_stop(root,t,n,kinds,frame,history,shard))
    assert tables(obs.decode()) == observations
    assert changes.decode().splitlines() == expected
    for name,value in [('changes.dat',changes),('counts.dat',counts),('observables.dat',obs)]:
        (root/name).write_bytes(value)
    return [case,seed,label,n,start,last,*(totals[k] for k in metrics),
            digest,sha(changes),sha(counts),sha(obs)],control


def check(root,reader):
    columns = ['variant','seed','case','ranks','first','last',*metrics,
               'frames_sha256','changes_sha256','counts_sha256','observations_sha256']
    rows = []
    equal = {}
    for case in cases:
        for seed in seeds:
            control = None
            for layout in layouts:
                label=layout[0]
                folder=root/case/str(seed)/label
                row,control=inspect(folder,reader,case,seed,layout,control)
                if case in dense:
                    assert equal.setdefault((seed,label),row[-4:-1])==row[-4:-1]
                rows.append(row)
            print(case,seed,'ok',flush=True)
    with (root/'contact.tsv').open('w') as f:
        out=csv.writer(f,delimiter='\t',lineterminator='\n')
        out.writerow(columns)
        out.writerows(rows)


if __name__ == '__main__':
    {'prepare':prepare,'check':check}[sys.argv[1]](*map(Path,sys.argv[2:]))
