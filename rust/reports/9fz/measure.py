"""Check rigid population labels against species counts, allocations and paired serial files."""
from hashlib import sha256
from pathlib import Path
import csv
import io
import sys

revision='f59d9176cf3306bdfcc856eca7d590251320b304'
fixed='4308a356040b7f5eec19f77193cd54226d947069'
batches=[(318392,318423,318425),(318427,318430,318433),(318435,318437,318439)]
styles=['distinct','shared','plain']
identity=['model','case','seed']
physical=['copy_numbers_time.dat','trajectory.xyz','final_coords.xyz','rng_state']
suffix=['copy_numbers_time.dat','observables_time.dat','final_coords.xyz','rng_state']


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def csv_rows(p):
    if not p.is_file():
        return []
    with p.open() as f:
        return list(csv.reader(f))


def sha(p):
    return sha256(p.read_bytes()).hexdigest()


def job(root,n,rev=revision):
    d=root/f'{n}.bcm11'
    lines=(d/'job.log').read_text().splitlines()
    assert lines[0]=='Testing '+rev and lines[-1]=='exit=0',n
    assert sha(d/'cpp')=='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
    return d


def native(folder,layout,t):
    lines=(folder/'restart.rsdat').read_text().splitlines()
    v=lines[0].split()[1]
    fields=lines[1].split()[1:]
    if v=='44':
        v=fields.pop(0)
    assert v==layout and int(fields[0])==t
    n,end=int(fields[1]),int(fields[3])
    ids=[int(row.split()[0]) for row in lines[3:3+n]]
    assert ids==sorted(set(ids)) and all(0<=i<end for i in ids)
    return n,end


def sample(folder,row):
    tag=row['model']
    cut=int(row['cut'])
    layout=row['layout']
    style=row['style']
    assert layout=={'dual':'20','birth':'18','both':'18','small':'15','cluster':'15'}[tag]
    path=folder/'rs'
    _,*counts=csv_rows(path/'copy_numbers_time.dat')
    assert len(counts)==11
    # These sites cannot bind in these fixtures. They give the number
    # of explicit bodies even in an attached or bound state.
    def populations(r):
        if tag=='dual':
            return int(r[6]),int(r[11])
        index={'birth':6,'both':3,'small':8,'cluster':8}[tag]
        return int(r[index]),0
    initial=sum(populations(counts[0]))
    final,end=native(path,layout,10)
    n,mid=native(folder/'split',layout,cut)
    assert (n,final)==(sum(populations(counts[cut])),sum(populations(counts[10])))
    assert initial<=mid<=end and 0<=mid-n<=end-final
    obs=csv_rows(path/'observables_time.dat')
    if style!='plain':
        labels,*rows=obs
        assert len(rows) in (10,11)
        values={int(t):dict(zip(labels[1:],map(int,r[1:])))
                for t,r in enumerate(rows,11-len(rows))}
        assert (path/'restart.rsdat').read_text().startswith('NERDSS-RS 44 ')
        for t in range(1,11):
            state=values[t]
            assert rows[t+len(rows)-11][0]==counts[t][0]
            a,b=populations(counts[t])
            if style=='shared':
                assert state['net']==a+b-int(tag=='dual')
            elif tag=='dual':
                assert (state['first'],state['second'])==(a,b)
            elif tag=='birth':
                assert state['first']==a
            else:
                assert state['first']+state['second']==initial+a
                if t in (cut,10):
                    assert state['first']==(mid if t==cut else end)
        expected=values[cut]
        for serial in (folder/'split/restart.dat',folder/f'RESTARTS/restart{cut}.dat'):
            raw=serial.read_bytes().split(b'#Observables')[1].split(b'#counterArrays')[0]
            num,*pairs=raw.decode().strip().splitlines()
            assert int(num)==len(expected)
            assert dict((k,int(v)) for k,v in (r.split() for r in pairs))==expected
    else:
        assert (path/'restart.rsdat').read_text().startswith('NERDSS-RS '+layout+' ')
    assert row['counts']==row['obs']==row['native']==row['to_cpp']==row['rng']=='1'
    assert (folder/'native/restart.rsdat').read_bytes()==(path/'restart.rsdat').read_bytes()
    for f in suffix:
        assert (folder/'native'/f).read_bytes()==(folder/'reimport'/f).read_bytes()
    if tag=='both':
        assert row['from_cpp']=='0'
        assert 'body removal requires RX1' in (folder/'import.log').read_text()
    else:
        assert row['from_cpp']=='1'
    mismatch=(tag,row['case'],row['seed'])==('both','replace','123')
    assert row['xyz']==str(int(not mismatch))
    if mismatch:
        # #164 can change assignment of motion draws on the next step.
        assert sha(folder/'DATA/final_coords.xyz')!=sha(path/'final_coords.xyz')
    physics=sha256(''.join(sha(path/f) for f in physical).encode()).hexdigest()
    return [initial,final,end-initial,end-final,physics,sha(path/'restart.rsdat')]


def table(root):
    dest=io.StringIO()
    writer=csv.writer(dest,delimiter='\t',lineterminator='\n')
    first=True
    for group in batches:
        seen={}
        for n,style in zip(group,styles):
            parent=job(root,n)
            for row in read(parent/'body.tsv'):
                if first:
                    writer.writerow(['job',*row,'initial','final','births','losses','physical_sha256','restart_sha256'])
                    first=False
                key=tuple(row[k] for k in identity)
                assert row['style']==style
                values=sample(parent/'-'.join(key),row)
                assert seen.setdefault(key,values[:-1])==values[:-1],(n,key)
                writer.writerow([n,*row.values(),*values])
    base=job(root,318392)
    repeat=job(root,318481,fixed)
    assert sha(base/'body.tsv')==sha(repeat/'body.tsv')
    for r in read(base/'body.tsv'):
        folder='-'.join(r[k] for k in identity)
        for name in [*physical,'observables_time.dat','restart.rsdat']:
            assert sha(base/folder/'rs'/name)==sha(repeat/folder/'rs'/name)
    return dest.getvalue()


if __name__=='__main__':
    if len(sys.argv)!=3 or not __debug__:
        raise SystemExit("use measure.py target/pbs OUTPUT")
    (Path(sys.argv[2])/'counts.tsv').write_text(table(Path(sys.argv[1])))
