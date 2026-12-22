"""Recover the three independent reaction index spaces from the two writers."""
import csv
import hashlib
import io
from pathlib import Path
import re
import sys

pre='28e719ac5266bee5286318ce9107efa0e67a7ede'
two='6dbda7aec6d08eb460107ad7a7ae873e5aab81a4'
fix='de0aadb210afc3cb73ce7c5fbce0f05e07d5626f'
driver='1c3828a08d2c4f9af81716cee514ab9915fc3af2'
base='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
diagnostic='b0c01c3100266d825c3c7e7056d7bd831bd098af8bf3d69aa553522950d4d619'
layouts=[('switch_first','STBBBBBBB'),('switch_after_transfer','TSBBBBBBB'),
         ('switch_middle','BBSBBTBBB'),('switch_pair','BBSBBTBBUB'),('switch_reverse','BBUBBTBBSB')]
original=[318131,318132,318133,318136,318137]
table='80acc8ca3aea7f82c64fc4f48b9d428e4ca1d6c3d0ceec50037d5e5363c0a062'
failed='856f116b64ade714b70bfea4f1fddbedb89de6b1f6b8aeda3510e35e91e6a22b'


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def job(root,n,rev,status=0,ref=None):
    d=root/f'{n}.bcm11'
    log=(d/'job.log').read_text()
    assert log.startswith(f'Testing {rev}\n') and log.endswith(f'exit={status}\n'),(n,log[-90:])
    if ref:
        assert digest(d/'cpp')==ref
    return d


def join(fields):
    return ','.join(map(str,fields))


def expected(layout):
    absolute=0
    forward=[]
    reverse=[]
    state={}
    for key in layout:
        if key=='T':
            transfer=absolute
        else:
            if key=='B':
                reverse.append(f'{absolute+1}/{len(forward)}')
            else:
                state[key]=len(forward)
            forward.append(absolute)
        absolute+=1+int(key in 'TB')
    return str(transfer),join(forward),join(reverse),join(state[k] for k in sorted(state))


def ids(path):
    body,rxn=path.read_text().split('#Reactions')
    rxn=rxn.split('#All Molecules')[0]
    tx=re.findall(r'^(\d+) 0 *\n7 0 *$',rxn,re.M)
    assert len(tx)==2 and int(tx[1])==int(tx[0])+1
    fw=re.findall(r'^(\d+) (\d+) nonspecified.*\n([01]) ',rxn,re.M)
    assert [int(j) for _,j,_ in fw]==list(range(len(fw)))
    back=re.findall(r'^(\d+) (\d+) *\n1 [01] 0 0 *\n[01].*\n(\d+) *$',rxn,re.M)
    assert [int(j) for _,j,_ in back]==list(range(7)),(path,back)
    switches=re.findall(r'^1 (\d+) -1 *$',body,re.M)
    assert sorted(switches)==sorted(j for _,j,k in fw if k=='0')
    return tx[0],join(i for i,_,_ in fw),join(f'{i}/{rel}' for i,_,rel in back),join(switches)


def verify(d,r,twice):
    def counts(folder):
        with (d/folder/'copy_numbers_time.dat').open() as f:
            names,*values=csv.reader(f)
        return names[1:], [tuple(map(int,row[1:])) for row in values]
    labels,values=counts('rs')
    names,cpp=counts('DATA')
    assert labels==names and cpp[:11]==values and len(values)==11
    cross=11 if r['cross']=='-' else int(r['cross'])
    for t,row in enumerate(values):
        kind=r['origin'] if t<cross else r['destination']
        a,b=((int(r['case']=='alternate'),)*2 if t<cross else (int(t>cross),int(twice and t>cross+1)))
        named=dict(zip(labels,row))
        assert [named[f'{kind}({k})'] for k in ('td1~U','td1~P','td2~B','td2~A')]==[1-a,a,1-b,b]
    frames=(d/'rs/trajectory.xyz').read_bytes().splitlines()
    assert len(frames)==110 and frames==(d/'DATA/trajectory.xyz').read_bytes().splitlines()[:110]
    assert digest(d/'rs/restart.rsdat')==digest(d/'native/restart.rsdat')
    for folder in ['native','import','back/DATA']:
        names,sub=counts(folder)
        assert names==labels and sub[:8]==values[3:] and sub[8:] in ([],[values[-1]])
        assert digest(d/folder/'final_coords.xyz')==digest(d/'rs/final_coords.xyz')
    for t in range(1,11):
        path=f'RESTARTS/rng_state{t}'
        ref=(d/'rs'/path).read_bytes()[:4996]
        for folder in (['.'] if t<=3 else ['.','native','import','back']):
            assert len(ref)==4996 and (d/folder/path).read_bytes()[:4996]==ref


def measure(root):
    yield 'job layout code tx forward reverse switch imports crosses table_sha256'.split()
    for i,(name,layout) in enumerate(layouts):
        for n in [original[i],318139+i]:
            broken=n<318139
            code=(pre if i<3 else two) if broken else fix
            d=job(root,n,code,int(broken),diagnostic)
            data=d/'compartment_switch.tsv'
            assert digest(data)==(failed if broken else table)
            rows=read(data)
            indices=set()
            for r in rows:
                sub=d/'-'.join(r[k] for k in ('direction','case','gap','seed'))
                assert ids(sub/'RESTARTS/restart3.dat')==expected(layout)
                got=ids(sub/'split/restart.dat')
                indices.add(got)
                if broken:
                    assert got!=expected(layout) and 'binary reaction mismatch' in (sub/'import.log').read_text()
                else:
                    assert got==expected(layout)
                    verify(sub,r,'U' in layout)
            result,=indices
            yield [n,name,code,*result,sum(int(r['from_cpp']) for r in rows),
                   sum(r['cross']!='-' for r in rows),digest(data)]


def encode(rows):
    buf=io.StringIO()
    csv.writer(buf,delimiter='\t',lineterminator='\n').writerows(rows)
    return buf.getvalue()


if __name__=='__main__':
    (Path(sys.argv[2])/'positions.tsv').write_text(encode(measure(Path(sys.argv[1]))))
