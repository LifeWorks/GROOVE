"""Compare small compartment templates and the two directions independently."""
import csv
from itertools import product
import math
from pathlib import Path
import subprocess
from site_switch import cpp,rust,root,exchange

fixture=Path('rust/tests/fixtures/compartment/transit')
shapes={'point':'x 0 0 0','arm':'x 2 0 0','rod':'x 2 0 0\ny -2 0 0',
        'center':'x 0 0 0\ny 2 0 0','tip':'x 0 0 0\ny 2 0 0'}
directions={'closed':(0,0),'inward':(1,0),'outward':(0,1),'both':(1,1)}
seeds=(1,2,7,17,123,832)


def prepare(path,shape,mode):
    path.mkdir()
    for name in ['A.mol','B.mol','initial.txt']:
        text=(fixture/name).read_text()
        if name.endswith('.mol'):
            if shape!='point':
                text=text.replace('Dr = [0,0,0]','Dr = [0.03,0.03,0.03]')
            text=text.replace('x 0 0 0',shapes[shape])
        (path/name).write_text(text)
    model=(fixture/'model.inp').read_text()
    if shape=='tip':
        model=model.replace('(x)','(y)')
    for rate,active in zip(('onRate3Dka','offRatekb'),directions[mode]):
        if not active:
            model=model.replace(rate+' = 1e7',rate+' = 0')
    (path/'model.inp').write_text(model)


def frames(folder,width):
    with (folder/'copy_numbers_time.dat').open() as f:
        names,*rows=csv.reader(f)
    assert len(rows) in (11,12)
    counts=[tuple(map(int,row[1:])) for row in rows[:11]]
    lines=(folder/'trajectory.xyz').read_text().splitlines()
    stride=(width+1)*2+2
    assert len(lines) in (11*stride,12*stride)
    poses=[lines[p+2:p+stride] for p in range(0,11*stride,stride)]
    return names,counts,poses


def inspect(poses,counts,width,mode):
    labels=[]
    for frame,row in zip(poses,counts):
        live=[]
        for line in frame[::width+1]:
            kind,*p=line.split()
            r=math.hypot(*map(float,p))
            assert kind in ('A','B')
            assert r>=24-2e-6 if kind=='A' else r<=24+2e-6
            live.append(kind)
        labels.append(live)
        assert tuple([live.count('A')]*width+[live.count('B')]*width)==row
    assert labels[0]==['A','B']
    moves=[0,0]
    simultaneous=0
    for old,new in zip(labels,labels[1:]):
        simultaneous+=sum(i!=j for i,j in zip(old,new))==2
        for a,b in zip(old,new):
            if a!=b:
                moves['AB'.index(a)]+=1
    assert all(enabled or not count for enabled,count in zip(directions[mode],moves))
    return [*moves,simultaneous]


def run(shape,mode,start,seed):
    d=root/f'{shape}-{mode}-{start}-{seed}'
    prepare(d,shape,mode)
    init=('-c','initial.txt') if start=='given' else ()
    args=['-f','model.inp','-s',str(seed),*init]
    with (d/'rust.log').open('w') as out:
        subprocess.run([rust,*args,'--out','rs'],cwd=d,stdout=out,stderr=out,timeout=30,check=True)
    width=len(shapes[shape].splitlines())
    rn,rc,rs=frames(d/'rs',width)
    result=inspect(rs,rc,width,mode)
    with (d/'cpp.log').open('w') as out:
        ret=subprocess.run([cpp,*args],cwd=d,stdout=out,stderr=out,timeout=30).returncode
    if ret:
        return [*result,ret,*['-']*6]
    cn,cc,cs=frames(d/'DATA',width)
    assert rn==cn,(d,rn,cn)
    def first(x,y):
        return next((i for i,(a,b) in enumerate(zip(x,y)) if a!=b),'-')
    rng=next((t for t in range(1,11) if (d/f'RESTARTS/rng_state{t}').read_bytes()[:4996]!=
              (d/f'rs/RESTARTS/rng_state{t}').read_bytes()[:4996]),'-')
    return [*result,ret,first(cc,rc),first(cs,rs),rng,*exchange(d,seed,init)]


def main():
    failed=0
    with (root/'transit.tsv').open('w') as out:
        writer=csv.writer(out,delimiter='\t',lineterminator='\n')
        writer.writerow('shape mode start seed enters exits simultaneous cpp counts xyz rng native import return'.split())
        for key in product(shapes,directions,('given','random'),seeds):
            result=run(*key)
            writer.writerow([*key,*result])
            print(*key,*result,flush=True)
            failed+=result[3:]!=[0,'-','-','-',1,1,1]
            out.flush()
    assert not failed,failed


if __name__=='__main__':
    main()
