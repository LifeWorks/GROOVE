"""Reconcile the signed channels, three serial paths and seven parallel segments."""
from collections import Counter, defaultdict
import csv
import hashlib
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
reference = 'b597253835477dbf2af98d0ba67eb74d04640619'
solver = 'b9654216286b03f2bcf2b1997df757b8ecd0f73e'
before = 'bdf308a030045de611191a98f2622840bc107b74'
driver = 'ddd37e249fd403dc1ce61098399bd7112c92c659'


def data(name):
    with (here/(name+'.tsv')).open() as file:
        return list(csv.reader(file, delimiter='\t'))[1:]


def check():
    simple = ('source','sink','parent')
    wanted = {f'{name}-{style}-{seed}' for name in (*simple,'growth','reuse','empty','zero')
              for style in (['separate'] if name in simple else ['shared','separate'])
              for seed in (1,3,123,207)}
    samples = defaultdict(list)
    for case, step, copies, time, a, b in data('samples'):
        samples[case].append((int(step),int(copies),float(time),[int(a)] if b=='-' else [int(a),int(b)]))
    assert set(samples)==wanted
    models = {}
    for case, name, style, seed, end, initial, lo, hi, labels, final in data('reference'):
        wanted.remove(case)
        assert case==f'{name}-{style}-{seed}'
        n, start = int(end), int(initial)
        assert n==(7 if name in ('reuse','empty') else 10)
        assert start==dict(source=12,sink=12,parent=4,empty=1).get(name,24)
        names = labels.split(',')
        expected = ['copies'] if style=='shared' else (
            ['lost'] if name=='sink' else ['made'] if name in simple else ['lost','made'])
        assert names==expected
        values, old, last_time, negative = [start], [start]*len(names), 0., 0
        for i, (step,count,time,row) in enumerate(samples[case],1):
            assert i==step and last_time<time and len(row)==len(names)
            assert count==sum(row)-(len(row)-1)*start
            for label, x, y in zip(names,row,old):
                if label=='lost':
                    assert x<=y
                if label=='made':
                    assert x>=y
                negative+=int(x<0)
            values.append(count)
            old, last_time = row, time
        assert old==list(map(int,final.split(','))) and len(values)==n+1
        assert (min(values),max(values))==(int(lo),int(hi))
        models[case] = (seed,end,str(negative))
    assert not wanted and sum(len(s) for s in samples.values())==392
    assert sum(int(r[2]) for r in models.values())==25
    assert min(x for rows in samples.values() for row in rows for x in row[-1])==-38
    complete, tags, splits = {}, Counter(), set()
    for case, seed, end, neg, a, b, c, d, first, last, sha in data('population'):
        assert models.pop(case)==(seed,end,neg) and [a,b,c,d]==['same']*4
        tags.update([first,last])
        assert re.fullmatch('[0-9a-f]{64}',sha)
        complete[case]=sha
        splits.update((case,str(i),end) for i in (1,4,int(end)-1))
    assert not models and tags=={'36':49,'37':39}
    differences = Counter()
    original, rerun = data('before'), data('exchange')
    assert len(original)==len(rerun)==132
    for prev, row in zip(original,rerun):
        splits.remove(tuple(row[:3]))
        assert prev==row[:16]+['diff']
        assert row[3:8]==['0']+['same']*4
        assert row[8:12]==row[13:17]==['0']+['same']*3
        assert row[12]==('same' if row[17]=='exact' else 'diff')
        assert 0<=float(row[18])<=7.11e-15
        differences[row[17]]+=1
    assert not splits and differences=={'exact':39,'centers':20,'centers+ids':6,'ids+order':38,'ids':29}
    todo = {(case,mode,part) for case in complete for mode in ('full','local','spatial','blocks')
            for part in (['full'] if mode=='full' else ['first','last'])}
    initial = {}
    parallel = data('parallel')
    for case, mode, part, ranks, threads, count, sha in parallel:
        todo.remove((case,mode,part))
        assert (ranks,threads)==(('2','2') if part=='last' else ('4','1'))
        assert re.fullmatch('[0-9a-f]{64}',sha)
        assert sha==(initial.setdefault(case,sha) if part=='first' else complete[case])
        assert int(count)>0
    assert not todo and sum(int(r[5]) for r in parallel)==5516
    return rerun, parallel


def original(root, rerun, parallel):
    def job(n, rev, prefix=()):
        folder=root/f'{n}.bcm11'
        log=(folder/'job.log').read_text().splitlines()
        assert log[:1+len(prefix)]==['Testing '+rev,*prefix]
        assert log[-1]==('exit=1' if n==317203 else 'exit=0')
        return folder
    for n,total in [(317201,590),(317204,501)]:
        log=(job(n,solver)/'job.log').read_text()
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    ref=job(317199,reference,['Source 317146.bcm11'])
    old=job(317203,solver,['Driver '+before,'Source 317199.bcm11'])
    serial=job(317206,solver,['Driver '+driver,'Source 317199.bcm11'])
    mpi=job(317207,solver,['Driver '+driver,'GUI job 317206.bcm11'])
    for path,name in [(ref,'reference'),(ref,'samples'),(old,'before'),(serial,'exchange'),
                      (serial,'population'),(mpi,'parallel')]:
        source='exchange' if name=='before' else name
        assert (path/(source+'.tsv')).read_bytes()==(here/(name+'.tsv')).read_bytes()

    def table(folder,name):
        with (folder/(name+'_time.dat')).open() as f:
            return list(csv.reader(f))
    def contents(path):
        return {p.relative_to(path):p.read_bytes() for p in path.rglob('*') if p.is_file()}
    def rng(path,i):
        return (path/'RESTARTS'/f'rng_state{i}').read_bytes()[:4996]
    for case, step, end, *fields in rerun:
        base=serial/case
        full=base/'full'
        observed=table(full,'observables')
        counts=table(full,'copy_numbers')
        peer=base/f'peer-{step}'
        n, t=int(end), int(step)
        if t==1:
            for name,expected in [('observables',observed),('copy_numbers',counts)]:
                assert table(ref/case/'DATA',name)==expected+[expected[-1]]
                assert table(base/'first',name)+table(base/'last',name)[2:]==expected
            assert (full/'final_coords.xyz').read_bytes()==(ref/case/'DATA/final_coords.xyz').read_bytes()
            for i in range(1,n+1):
                assert len(rng(ref/case,i))==4996 and rng(ref/case,i)==rng(base/'export',i)
        tail=observed[-(n-t):]
        assert table(peer/'DATA','observables') in (tail,tail+[tail[-1]])
        assert table(peer/'DATA','copy_numbers')==[counts[0],*counts[t+1:],counts[-1]]
        stream=rng(base/'export',n)
        assert rng(peer,n)==stream
        for tag in ('reload','incoming'):
            path=base/f'{tag}-{step}'
            assert table(path,'observables')==[observed[0],*observed[-(n-t+1):]]
            assert table(path,'copy_numbers')==[counts[0],*counts[t+1:]]
            assert rng(path,n)==stream
            same=(path/'restart.rsdat').read_bytes()==(full/'restart.rsdat').read_bytes()
            assert same==(tag=='reload' or fields[14]=='exact')
    for case,mode,part,_,_,total,sha in parallel:
        files=contents(mpi/f'model-{case}'/f'{mode}-{part}')
        assert files==contents(serial/case/part) and len(files)==int(total)
        assert hashlib.sha256(files[Path('restart.rsdat')]).hexdigest()==sha


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    records=check()
    if len(sys.argv)==2:
        original(Path(sys.argv[1]),*records)
    print('44 populations, 392 samples, 132 serial splits, 308 MPI segments, 5516 files')
