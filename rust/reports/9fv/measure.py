"""Reconstruct the counters at every edit, cut, native import and serial return."""
from pathlib import Path
import csv
import hashlib
import io
import sys

code='a89a1134453b48970036d8d1bb78edb175f0bc55'
control='de0aadb210afc3cb73ce7c5fbce0f05e07d5626f'
jobs={318186:'distinct',318187:'shared',318188:'overlap'}
keys='boundary sites copies seed mode'.split()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def data(p):
    with p.open() as f:
        return list(csv.reader(f))


def verify(folder,style):
    names,*samples=data(folder/'copy_numbers_time.dat')
    labels,*series=data(folder/'observables_time.dat')
    kinds=[k for k in 'DE' if k+'(x~P)' in names]
    assert labels==['Time (s)',*(kinds if style=='distinct' else ['activity'])]
    assert len(samples)==len(series)
    rows=[]
    for actual,sample in zip(samples,series):
        state=dict(zip(names[1:],map(int,actual[1:])))
        on=[state[k+'(x~P)'] for k in kinds]
        bonds=sum(state[f'A(a2!1).{k}(b2!1)'] for k in kinds)
        assert bonds<=1 and sum(on)>=bonds
        cumulative=on if style=='distinct' else [sum(on)]
        expected=on if style=='distinct' else [sum(on)+bonds*int(style=='overlap')]
        assert sample==[actual[0],*map(str,expected)],(folder,sample,expected)
        rows.append((sum(on),bonds))
    report=(folder/'restart.rsdat').read_text().splitlines()
    assert report[0].startswith('NERDSS-RS 44 ')
    assert list(map(int,report[-len(cumulative):]))==cumulative
    if (folder/'restart.dat').exists():
        section=(folder/'restart.dat').read_text().split('#Observables')[1].split('#counterArrays')[0]
        size,*stored=section.strip().splitlines()
        assert int(size)==len(expected)
        assert [s.split() for s in stored]==[[k,str(v)] for k,v in zip(labels[1:],expected)]
    return rows


def measure(root):
    yield ['job','scheme',*keys,'part','activations','bound_frames','samples','observed_sha256','restart_sha256']
    old=root/'318150.bcm11'
    assert (old/'job.log').read_text().startswith('Testing '+control+'\n')
    for n,style in jobs.items():
        job=root/f'{n}.bcm11'
        log=(job/'job.log').read_text()
        assert log.startswith('Testing '+code+'\n') and log.endswith('exit=0\n')
        assert digest(job/'cpp')=='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
        assert digest(job/'sphere')=='c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b'
        rows=read(job/'rigid_sequence.tsv')
        assert len(rows)==48
        for r,previous in zip(rows,read(old/'rigid_sequence.tsv')):
            assert all(v==previous[k] for k,v in r.items() if k not in ['versions','direct_sha','late_sha'])
            key=[r[k] for k in keys]
            folder='-'.join(key)
            d=job/folder
            assert r['versions']=='39,44,44,44,44'
            for path in ['p2','p3','p4','p5','wait','ready','expanded','complete','cut']:
                verify(d/path,style)
            for label in ['direct','late']:
                direct=d/label
                samples=verify(direct,style)
                final=digest(direct/'restart.rsdat')
                assert final==r[label+'_sha']
                # Labelling leaves the original dynamics unchanged.
                for name in ['trajectory.xyz','copy_numbers_time.dat','rng_state','transition_matrix_time.dat']:
                    assert digest(direct/name)==digest(old/folder/label/name)
                reference=data(direct/'observables_time.dat')
                if label=='direct':
                    native=[f'n{i}' for i in range(1,6)]
                    imported=['foreign',*(f's{i}' for i in range(1,6))]
                    dest,begin='immediate',1
                else:
                    native,imported,dest,begin=['resume'],['late_in'],'later',6
                for peer in native+imported:
                    if peer in native:
                        assert digest(d/peer/'restart.rsdat')==final
                    actual=data(d/peer/'observables_time.dat')
                    assert actual==([reference[0]]+reference[-5:] if peer=='resume' else reference)
                cpp=data(d/dest/'DATA/observables_time.dat')
                suffix=reference[-(10-begin):]
                assert cpp==suffix or cpp==suffix+[suffix[-1]]
                yield [n,style,*key,label,samples[-1][0],sum(b for _,b in samples),len(samples),
                       digest(direct/'observables_time.dat'),final]


def encode(rows):
    buf=io.StringIO()
    csv.writer(buf,delimiter='\t',lineterminator='\n').writerows(rows)
    return buf.getvalue()


if __name__=='__main__':
    (Path(sys.argv[2])/'edits.tsv').write_text(encode(measure(Path(sys.argv[1]))))
