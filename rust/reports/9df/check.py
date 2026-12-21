"""Derive state counts from occupancy and check both serial and MPI restarts."""
from collections import Counter, defaultdict
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
reference='b0be73800eec4e13926ca4c2798f4703e8300421'
solver='cdc782033446855fc053d66680093c46f82e1a32'
driver='e3038009d19efba1b221f95fc0d4a1e58e5bc98a'
modes=('release','retry','free','slow','busy')


def data(name):
    with (here/(name+'.tsv')).open() as f:
        return list(csv.reader(f,delimiter='\t'))[1:]


def samples():
    todo={(k,d,style,str(seed)) for k in modes for d in ('up','down')
          for style in ('single','separate','shared') for seed in (1,3,123,207)}
    series=defaultdict(list)
    for case,i,time,counts,observed in data('samples'):
        assert int(i)==len(series[case])+1 and float(time)==int(i)/10000000
        series[case].append((counts,observed))
    switches=Counter()
    for case,kind,direction,style,seed,rc,cols,labels,first,last in data('reference'):
        todo.remove((kind,direction,style,seed))
        assert case==f'{kind}-{direction}-{style}-{seed}' and rc=='0'
        state='U' if direction=='up' else 'P'
        assert cols==f'A(s),B(s~U),B(s~P),A(s!1).B(s~{state}!1)'
        assert labels==('bound,events' if style=='separate' else 'events')
        assert len(series[case])==10 and [first,last]==[series[case][i][1] for i in (0,-1)]
        prior,occupied=0,0
        for i,(counts,observed) in enumerate(series[case],1):
            a,u,p,bond=map(int,counts.split(','))
            assert a+bond==1 and u+p+bond==1 and min(a,u,p,bond)>=0
            current=p if direction=='up' else u
            assert current>=prior
            if current>prior:
                switches[kind,'coupled' if occupied else 'free']+=1
            events=current+int(direction=='down')
            expected={'single':[events],'shared':[bond+current],'separate':[bond,events]}[style]
            assert expected==list(map(int,observed.split(',')))
            if kind=='release':
                assert current==int(i>1)
            if kind=='free':
                assert current==1
            if kind=='retry':
                assert current==0
            prior,occupied=current,bond
    assert not todo and len(series)==120
    print('changes by preceding bond and control',dict(sorted(switches.items())))
    return series


def check():
    series=samples()
    final={}
    for case,seed,end,stock,adjusted,counts,xyz,rng,sha in data('population'):
        assert case not in final and case.endswith('-'+seed) and end=='10'
        assert [stock,adjusted,counts,xyz,rng]==['same']*5 and re.fullmatch('[a-f0-9]{64}',sha)
        final[case]=sha
    assert set(final)==set(series)
    want={(case,str(i)) for case in series for i in (1,4,9)}
    variation=Counter()
    exchange=data('exchange')
    for row in exchange:
        want.remove(tuple(row[:2]))
        assert row[2:7]==['0']+['same']*4 and row[7:11]==row[12:]==['0']+['same']*3
        assert row[11] in ('same','diff')
        if row[11]=='diff':
            variation[row[0].split('-')[0]]+=1
    assert not want and variation=={'busy':18,'slow':18,'free':24,'release':12}
    want={(case,part) for case in series for part in ('full','first','last')}
    segments=data('parallel')
    for case,mode,part,ranks,threads,n,sha in segments:
        want.remove((case,part))
        assert mode==('full' if part=='full' else 'contacts')
        assert (ranks,threads)==(('2','2') if part=='last' else ('4','1'))
        assert re.fullmatch('[0-9a-f]{64}',sha) and int(n)>0
        if part!='first':
            assert sha==final[case]
    assert not want
    return series,exchange,segments


def verify(root,series,exchange,segments):
    def job(n,rev,prefix=()):
        folder=root/f'{n}.bcm11'
        rows=(folder/'job.log').read_text().splitlines()
        assert rows[:1+len(prefix)]==['Testing '+rev,*prefix] and rows[-1]=='exit=0'
        return folder
    def files(folder):
        return {f.relative_to(folder):f.read_bytes() for f in folder.rglob('*') if f.is_file()}
    def stream(folder,i):
        contents=(folder/'RESTARTS'/f'rng_state{i}').read_bytes()
        assert len(contents)==5000
        return contents[:4996]
    def table(folder,kind):
        with (folder/(kind+'_time.dat')).open() as f:
            return list(csv.reader(f))
    reference_dir=job(317226,reference,['Source 317146.bcm11'])
    serial=job(317230,solver,['Driver '+driver,'Coupled 317226.bcm11'])
    mpi=job(317232,solver,['Driver '+driver,'GUI job 317230.bcm11'])
    for n,total in [(317228,598),(317229,509)]:
        log=(job(n,solver)/'job.log').read_text()
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total
    for folder,fileset in [(reference_dir,['reference','samples']),(serial,['exchange','population']),(mpi,['parallel'])]:
        for file in fileset:
            assert (folder/(file+'.tsv')).read_bytes()==(here/(file+'.tsv')).read_bytes()
    largest=0.
    for row in exchange:
        case,t=row[0],int(row[1])
        ref,base=reference_dir/case,serial/case
        full=base/'full'
        native=(full/'restart.rsdat').read_bytes()
        counts=table(full,'copy_numbers')
        labels=table(full,'observables')
        if t==1:
            assert native.startswith(b'NERDSS-RS 38 ') and native==(base/'last/restart.rsdat').read_bytes()
            for i,(cnt,label) in enumerate(series[case],1):
                assert counts[i+1][1:]==cnt.split(',') and labels[-11+i][1:]==label.split(',')
                assert stream(ref,i)==stream(base/'export',i)
            for name in ('initial.txt','parms.inp','A.mol','B.mol'):
                assert (ref/name).read_bytes()==(base/name).read_bytes()
            for kind,rows in [('copy_numbers',counts),('observables',labels)]:
                assert table(ref/'DATA',kind)==rows+[rows[-1]]
                assert table(base/'first',kind)+table(base/'last',kind)[2:]==rows
            assert (full/'final_coords.xyz').read_bytes()==(ref/'DATA/final_coords.xyz').read_bytes()
            for file,repeat in [('transition_matrix_time.dat',103),('bound_pair_time.dat',1),
                                ('event_counters_time.dat',2)]:
                original=(ref/'DATA'/file).read_bytes().splitlines(keepends=True)
                current=(full/file).read_bytes().splitlines(keepends=True)
                if file=='event_counters_time.dat' and current[-1].startswith(b'time (s)'):
                    repeat=1
                assert original==current+current[-repeat:],(case,file,len(original),len(current))
        for part in ('reload','incoming'):
            out=base/f'{part}-{t}'
            assert table(out,'copy_numbers')==[counts[0],*counts[t+1:]]
            assert table(out,'observables')==[labels[0],*labels[-(11-t):]]
            assert stream(out,10)==stream(ref,10)
            final=(out/'restart.rsdat').read_bytes()
            assert (native==final)==(part=='reload' or row[11]=='same')
            if native!=final:
                a,b=native.splitlines(),final.splitlines()
                assert a[1:3]==b[1:3] and a[5:]==b[5:] and int(a[1].split()[3])==2
                for j in (3,4):
                    p,q=a[j].split(),b[j].split()
                    assert p[:2]+p[5:]==q[:2]+q[5:]
                    for x,y in zip(p[2:5],q[2:5]):
                        assert abs(float(x)-float(y))<=1e-12
                        largest=max(largest,abs(float(x)-float(y)))
        peer=base/f'peer-{t}'
        assert stream(peer,10)==stream(ref,10)
        tail=labels[-(10-t):]
        assert table(peer/'DATA','observables') in (tail,tail+[tail[-1]])
        assert table(peer/'DATA','copy_numbers')==[counts[0],*counts[t+1:],counts[-1]]
    print('largest coordinate delta',largest)
    for case,mode,part,_,_,n,sha in segments:
        out=files(mpi/f'model-{case}'/f'{mode}-{part}')
        assert len(out)==int(n) and out==files(serial/case/part)
        assert hashlib.sha256(out[Path('restart.rsdat')]).hexdigest()==sha


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    results=check()
    if len(sys.argv)==2:
        verify(Path(sys.argv[1]),*results)
    print('120 models, 1200 samples, 360 splits, 360 MPI segments,',
          sum(int(r[5]) for r in results[-1]),'files')
