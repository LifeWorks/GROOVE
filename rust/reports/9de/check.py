"""Check signed point labels, four restart paths and deterministic MPI."""
from collections import Counter, defaultdict
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
MPI_JOB=317227
ref='d51f0d87ff265ed29c521e6d8b3a93099f670d41'
fixed='598ea76dc7225a32ad75571e74074aab5596469f'
first='2bdef7755b1e5a8a9b4665a6719f85e8d72e9a59'
ids='a6eae1b3fc907cc4be90a2414b38f0889b978631'
added='986592141d4a32257bd3a54c6fec688836ad39e6'
driver='7086f2783b07c105c1bc36a585b70d378ea03fae'
solver='dc40815d1b60cffeeadacda87a55337be0fd3800'
types=('free','bound','sink','cycle','attached','coupled','slow','never')


def data(name):
    with (here/(name+'.tsv')).open() as f:
        return list(csv.reader(f,delimiter='\t'))[1:]


def check_samples():
    todo={f'{kind}-{style}-{seed}' for kind in types for style in ('single','shared','separate')
          for seed in (1,3,123,207)}
    samples,raw=data('samples'),data('original_samples')
    assert len(samples)==len(raw)==960
    history=defaultdict(list)
    offsets=set()
    for fixed_row, stock in zip(samples,raw):
        case,step,time,count,counts=fixed_row
        name,style,_=case.split('-')
        i=int(step)
        assert stock[:4]==fixed_row[:4] and i==len(history[case])+1 and float(time)==i/100000
        a,r,c,bond=map(int,count.split(','))
        assert r+bond==1 and bond in (0,1)
        if name in ('free','bound','cycle','attached','sink'):
            assert a+bond==1 and bond==int(name in ('bound','attached'))
            assert c==dict(free=i,bound=i-1,cycle=1,attached=int(i>1),sink=0)[name]
            live, start=c,int(name in ('sink','cycle','attached'))
            if name in ('cycle','attached'):
                made=i+int(name=='cycle')
                channels=[bond,c+1-made,made]
            else:
                channels=[bond,c]
        else:
            assert c==0 and a+bond in (0,1)
            live,start=a+bond,1
            channels=[bond,live]
        expected={'single':[live], 'shared':[live-start+bond], 'separate':channels}[style]
        assert list(map(int,counts.split(',')))==expected
        history[case].append((count,counts))
        if name=='bound' and style!='shared':
            expected[-1]+=1
            offsets.add(case)
        assert list(map(int,stock[-1].split(',')))==expected
    assert len(offsets)==8 and set(history)==todo
    original,corrected=data('original'),data('reference')
    assert len(original)==len(corrected)==96
    for row,stock in zip(corrected,original):
        case,name,style,seed,rc,header,labels,x,y=row
        assert case==f'{name}-{style}-{seed}' and rc=='0'
        todo.remove(case)
        assert row[:7]==stock[:7] and (row!=stock)==(case in offsets)
        assert header=='A(a),R(r),C(a),A(a!1).R(r!1)'
        if style=='separate':
            fields={'free':'bound,made','bound':'bound,made','cycle':'bound,lost,made',
                    'attached':'bound,lost,made'}.get(name,'bound,lost')
            assert labels==fields
        else:
            assert labels=='net'
        assert len(history[case])==10 and [x,y]==[history[case][i][1] for i in (0,-1)]
    assert not todo
    return history,offsets


def check():
    history,offsets=check_samples()
    final={}
    for case,seed,end,stock,labels,counts,xyz,rng,sha in data('population'):
        assert case not in final and case.endswith('-'+seed) and end=='10'
        assert stock==('diff' if case in offsets else 'same')
        assert [labels,counts,xyz,rng]==['same']*4
        assert re.fullmatch('[0-9a-f]{64}',sha)
        final[case]=sha
    assert set(final)==set(history)
    before,initial,results=data('before'),data('initial'),data('exchange')
    assert len(before)==len(initial)==len(results)==288
    todo={(case,str(i)) for case in final for i in (1,4,9)}
    changes=Counter()
    for old,prev,row in zip(before,initial,results):
        case,step=row[:2]
        todo.remove((case,step))
        assert row[:7]==old[:7]==prev[:7] and row[2:7]==['0']+['same']*4
        assert row[17:]==old[17:]==prev[17:]==['0']+['same']*3
        assert row[7:11]==prev[7:11]==['0']+['same']*3
        assert row[11] in ('same','diff')
        if case in offsets:
            assert row[12:17]==prev[12:17]==old[12:17]==['1']+['-']*4
        else:
            for check_row in (row,prev,old):
                assert check_row[12:17]==check_row[7:12]
        if old[7]!='0':
            assert old[7:12]==['1']+['-']*4 and prev[11]=='same'
            changes['recovered']+=1
        else:
            assert old==prev
        if row!=prev:
            assert prev[11]=='diff' and row[11]=='same'
            assert case.startswith(('attached-separate-','cycle-separate-'))
            changes['product']+=1
        if row[11]=='diff':
            changes['centers' if case.startswith('bound-') else 'ids']+=1
    assert not todo and changes=={'recovered':93,'product':20,'centers':12,'ids':40},changes
    todo={(case,part) for case in final for part in ('full','first','last')}
    segments=data('parallel')
    for case,mode,part,ranks,threads,n,sha in segments:
        todo.remove((case,part))
        assert mode==('full' if part=='full' else 'contacts')
        assert (ranks,threads)==(('2','2') if part=='last' else ('4','1'))
        assert int(n)>0 and re.fullmatch('[0-9a-f]{64}',sha)
        if part!='first':
            assert sha==final[case]
    assert not todo
    return history,offsets,results,segments


def variation(a,b):
    left,right=[(path/'restart.rsdat').read_text().splitlines() for path in (a,b)]
    if left==right:
        return 'exact',0.
    x,y=left[1].split(),right[1].split()
    assert x[:5]+x[6:]==y[:5]+y[6:] and left[2]==right[2]
    count=int(x[3])
    assert left[3+count:]==right[3+count:]
    changes=set()
    if x[5]!=y[5]:
        changes.add('ids')
    delta=0.
    for i in range(3,count+3):
        p,q=left[i].split(),right[i].split()
        assert p[1]==q[1] and p[5:]==q[5:]
        if p[0]!=q[0]:
            changes.add('ids')
        for c,d in zip(p[2:5],q[2:5]):
            if c!=d:
                changes.add('centers')
                delta=max(delta,abs(float(c)-float(d)))
    assert changes and delta<=1e-12
    return '+'.join(sorted(changes)),delta


def verify(root,history,offsets,results,segments):
    def job(n,rev,prefix=()):
        dest=root/f'{n}.bcm11'
        log=(dest/'job.log').read_text().splitlines()
        assert log[:1+len(prefix)]==['Testing '+rev,*prefix]
        assert log[-1]==('exit=1' if n==317217 else 'exit=0')
        return dest
    for n,rev,total in [(317214,first,592),(317215,first,503),(317220,ids,594),(317221,added,595),
                        (317223,solver,596),(317224,solver,507)]:
        log=(job(n,rev)/'job.log').read_text()
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total,(n,total)
    stock=job(317210,ref,['Source 317146.bcm11'])
    adj=job(317216,fixed,['Source 317146.bcm11'])
    args=['Driver '+driver,'Source 317210.bcm11','Adjusted 317216.bcm11']
    runs=[job(n,rev,args) for n,rev in [(317217,first),(317219,ids),(317222,solver)]]
    before,initial,serial=runs
    mpi=job(MPI_JOB,solver,['Driver '+driver,'GUI job 317222.bcm11'])
    for src,original,archived in [(stock,'reference','original'),(stock,'samples','original_samples'),
                                  (adj,'reference','reference'),(adj,'samples','samples'),
                                  (before,'exchange','before'),(initial,'exchange','initial'),
                                  (serial,'exchange','exchange'),(mpi,'parallel','parallel')]:
        assert (src/(original+'.tsv')).read_bytes()==(here/(archived+'.tsv')).read_bytes()
    for folder in runs:
        assert (folder/'population.tsv').read_bytes()==(here/'population.tsv').read_bytes()
    def table(dir,kind):
        with (dir/(kind+'_time.dat')).open() as f:
            return list(csv.reader(f))
    def rng(dir,i):
        state=(dir/'RESTARTS'/f'rng_state{i}').read_bytes()
        assert len(state)==5000
        return state[:4996]
    def files(dir):
        return {p.relative_to(dir):p.read_bytes() for p in dir.rglob('*') if p.is_file()}
    changed=Counter()
    maxerr=0.
    for row in results:
        name,split=row[:2]
        case=serial/name
        full=case/'full'
        t=int(split)
        cn=table(full,'copy_numbers')
        obs=table(full,'observables')
        if t==1:
            for i,(counts,labels) in enumerate(history[name],1):
                assert cn[1+i][1:]==counts.split(',') and obs[-11+i][1:]==labels.split(',')
            for file in ('parms.inp','initial.txt','A.mol','C.mol','R.mol'):
                assert (case/file).read_bytes()==(stock/name/file).read_bytes()==(adj/name/file).read_bytes()
            for source in (stock/name,adj/name):
                assert table(source/'DATA','copy_numbers')==cn+[cn[-1]]
                matches=table(source/'DATA','observables')==obs+[obs[-1]]
                assert matches==(source.parent==adj or name not in offsets)
                assert (full/'final_coords.xyz').read_bytes()==(source/'DATA/final_coords.xyz').read_bytes()
                for i in range(1,11):
                    assert rng(source,i)==rng(case/'export',i)
            for kind,all_rows in [('observables',obs),('copy_numbers',cn)]:
                assert all_rows==table(case/'first',kind)+table(case/'last',kind)[2:]
            assert (case/'last/restart.rsdat').read_bytes()==(full/'restart.rsdat').read_bytes()
        for tag in ('incoming','original','reload'):
            if name in offsets and tag=='original':
                assert 'population observable total mismatch' in (case/f'{tag}-{split}.log').read_text()
                continue
            out=case/f'{tag}-{split}'
            assert table(out,'observables')==[obs[0],*obs[-(11-t):]]
            assert table(out,'copy_numbers')==[cn[0],*cn[t+1:]]
            assert rng(out,10)==rng(case/'export',10)
            kind,error=variation(full,out)
            if tag=='reload':
                assert kind=='exact'
            else:
                assert (kind=='exact')==(row[11]=='same')
                if tag=='incoming':
                    changed[kind]+=1
                    maxerr=max(maxerr,error)
        peer=case/f'peer-{split}'
        tail=obs[-(10-t):]
        assert table(peer/'DATA','observables') in (tail,tail+[tail[-1]])
        assert table(peer/'DATA','copy_numbers')==[cn[0],*cn[t+1:],cn[-1]]
        assert rng(peer,10)==rng(case/'export',10)
    print('incoming',changed,'max delta',maxerr)
    assert changed=={'exact':236,'ids':40,'centers':12}
    for name,mode,part,_,_,n,sha in segments:
        content=files(mpi/f'model-{name}'/f'{mode}-{part}')
        assert len(content)==int(n) and content==files(serial/name/part)
        assert hashlib.sha256(content[Path('restart.rsdat')]).hexdigest()==sha


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    checked=check()
    if len(sys.argv)==2:
        verify(Path(sys.argv[1]),*checked)
    print('96 models, 960 samples, 288 splits, 24 #143 diagnostics, 288 MPI segments,',
          sum(int(r[5]) for r in checked[-1]),'files')
