"""Whole-body counters for distinct soluble sources, turnover and surface anchors."""
import csv
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess
from serial_diagnostic import serial_diagnostic
from site_switch import cpp, rust, root, exchange

inputs=Path('sample_inputs')
fixtures=Path('rust/tests/fixtures')
models={
    'dual':('two_sources','gagLatticeRemodeling/1-initialAssemblyInSolution/parm.inp',['IL','gag','pol']),
    'both':('bulk_population','gag_coat/solution/parms.inp',['gag']),
    'birth':('bulk_population','RefinedGagSphere/R65/parm_R65.inp',['A_R65']),
    'cluster':('multi_anchor','clathrin_invitro_invivo/invitro/parms.inp',['IL','clat']),
    'small':('multi_anchor','pucadyil/parms_pucadyil_ka3d.inp',['IL','clat']),
}


def cases(group):
    seeds=[123,1,2,3]
    if group=='dual':
        yield from product(['dual'],'first second both random far wall equal distinct'.split(),seeds)
    elif group=='bulk':
        yield from product(['birth','both'],'random far held cycle growth'.split(),seeds)
        yield from product(['both'],['loss','replace'],seeds)
    elif group=='anchor':
        yield from product(['small','cluster'],['random','far','wall'],seeds)
        yield from product(['cluster'],['growth'],seeds)
        for tag,case,seed in product(['small','cluster'],['held','escape'],seeds):
            yield tag,case+str(seed),seed
        for i in range(1,5):
            yield 'cluster','partial'+str(i),i
    else:
        raise ValueError(group)


def prepare(d,tag,case,style):
    d.mkdir()
    group,path,templates=models[tag]
    source=inputs/path
    for name in templates:
        out='A' if name=='A_R65' else name
        shutil.copy(source.with_name(name+'.mol'),d/(out+'.mol'))
    key='growth' if case=='replace' else 'random' if case=='loss' else case
    raw=key if tag=='dual' else tag+'_'+key
    edits,coords,_=(fixtures/group/(raw+'.case')).read_text().split('---\n',2)
    lines=source.read_text().splitlines()
    for entry in edits.splitlines():
        i,value=entry.split(' ',1)
        if i.startswith('+'):
            lines.insert(int(i),value)
        else:
            lines[int(i)]=value
    if coords:
        (d/'coords').write_text(coords)
    names=['first','second'] if style=='distinct' else ['net','net']
    assert style in ('distinct','shared','plain')
    changes=0
    for i,row in enumerate(lines):
        clean=''.join(row.split('#')[0].split())
        if clean.startswith('0->') or clean.endswith('->0'):
            if clean.endswith('->0') and case in ('loss','replace'):
                assert 'onRate3Dka' in lines[i+1]
                lines[i+1]='    onRate3Dka = 2e5'
            if style!='plain':
                lines[i]+='\n    observeLabel = '+names[changes]
            changes+=1
    assert changes==(1 if tag=='birth' else 2)
    order=os.getenv('DUAL_ORDER','standard')
    if order!='standard':
        assert tag=='dual' and order in ('reverse','middle','after')
        i,j=[k for k,line in enumerate(lines) if ''.join(line.split()).startswith('0->')]
        if order=='reverse':
            lines[i:i+2],lines[j:j+2]=lines[j:j+2],lines[i:i+2]
        else:
            # Move complete rows with their rate and label. Keep the source
            # input order on either side of the reversible reaction block.
            second=lines[j:j+2]
            del lines[j:j+2]
            first=lines[i:i+2]
            del lines[i:i+2]
            target=next(k for k,line in enumerate(lines) if line.strip().lower()=='end reactions')
            lines[target:target]=first+second if order=='after' else second
            if order=='middle':
                lines[i:i]=first
    pattern=os.getenv('BODY_PATTERN','standard')
    if pattern!='standard':
        assert pattern in ('reverse','rotate')
        changed=0
        for i,row in enumerate(lines):
            line,sep,tail=row.partition('\n')
            left,arrow,right=''.join(line.partition('#')[0].split()).partition('->')
            if arrow and '0' in (left,right):
                body=right if left=='0' else left
                name,items=body[:-1].split('(')
                sites=items.split(',')
                assert body.endswith(')') and len(sites)>=3
                if pattern=='reverse':
                    sites.reverse()
                    empty='0'
                else:
                    sites=sites[1:]+sites[:1]
                    empty='NuLl' if left=='0' else 'NULL'
                value=f"{name}({','.join(sites)})"
                lhs,rhs=(empty,value) if left=='0' else (value,empty)
                lines[i]=f'    {lhs} -> {rhs}'+sep+tail
                changed+=1
        assert changed==changes
    text='\n'.join(lines).replace('start parameters','start parameters\n    RNGwrite = 1')
    (d/'model.inp').write_text(text+'\n')
    return ['-c','coords'] if coords else []


def equal(actual,expected):
    return int(actual==expected or (bool(expected) and actual==expected+[expected[-1]]))


def rows(path):
    if not path.is_file():
        return []
    with path.open() as f:
        return list(csv.reader(f))


def set_contact(d,tag,case,seed):
    """Repeat the two_sources and bulk_population construction at this orientation."""
    if case not in ('equal','distinct','held','cycle'):
        return
    frame=(root/f'{tag}-far-{seed}/DATA/trajectory.xyz').read_text().splitlines()
    width=8 if tag=='birth' else 6
    assert int(frame[0])==2*width
    xyz=[list(map(float,r.split()[1:])) for r in frame[2:2+2*width]]
    if tag=='dual':
        a,b,sigma=(2,8,2.213754) if case=='equal' else (4,9,0.417715)
        delta=tuple(x-y+c for x,y,c in zip(xyz[a],xyz[b],(40.,0.,0.)))
        length=sum(v*v for v in delta)**0.5
        near=tuple(v*(1+(sigma+0.002)/length) for v in delta)
    else:
        dx=-(1.+0.005) if tag=='both' else 0.850608+0.005
        near=tuple(a-b+c for a,b,c in zip(xyz[1],xyz[width+1],(40.+dx,0.,0.)))
    path=d/'coords'
    first,second=path.read_text().splitlines()
    replacement=second[:-24]+''.join(f'{x:8.3f}' for x in near)
    if seed==123:
        assert replacement==second,(d,replacement,second)
    path.write_text(first+'\n'+replacement+'\n')


def run(tag,case,seed,style,cut):
    d=root/f'{tag}-{case}-{seed}'
    coordinates=prepare(d,tag,case,style)
    set_contact(d,tag,case,seed)
    start=['-s',str(seed),*coordinates]
    def invoke(name,command):
        with (d/(name+'.log')).open('w') as f:
            return subprocess.run(command,stdout=f,stderr=f,cwd=d,timeout=90).returncode==0
    args=['-f','model.inp']
    if not invoke('rust',[rust,*args,*start,'--out','rs']):
        assert seed!=123 and case in ('equal','distinct','held','cycle'),d
        line = (d/'rust.log').read_text().splitlines()[-1]
        assert serial_diagnostic(line) == 'overlapping free sites in supplied coordinates', d
        return ['overlap']+['-']*7
    assert invoke('cpp',[cpp,*args,*start])
    result=exchange(d,seed,coordinates,step=cut)
    native=(d/'rs/restart.rsdat').read_text().splitlines()
    if style!='plain':
        assert native[0].startswith('NERDSS-RS 44 ')
    if result[0]=='failed':
        assert invoke('local',[rust,*args,*start,'--until',str(cut),'--out','local'])
        assert invoke('resume',[rust,*args,'-r','local/restart.rsdat','--out','resume'])
        assert (d/'resume/restart.rsdat').read_bytes()==(d/'rs/restart.rsdat').read_bytes()
        result=[1,'skip','skip']
    else:
        assert result[0]==1
        assert invoke('reimport',[rust,*args,'--import-cpp','split/restart.dat','--cpp-rng',
                                  'split/rng_state','--out','reimport'])
        for file in ['copy_numbers_time.dat','observables_time.dat','rng_state','final_coords.xyz']:
            assert (d/'native'/file).read_bytes()==(d/'reimport'/file).read_bytes(),(d,file)
    counts=rows(d/'rs/copy_numbers_time.dat')
    obs=rows(d/'rs/observables_time.dat')
    header,*samples=counts
    assert header[0]=='Time (s)' and len(samples)==11 and (style=='plain' or obs)
    def same(file):
        return (d/'rs'/file).read_bytes()==(d/'DATA'/file).read_bytes()
    rng=all((d/f'rs/RESTARTS/rng_state{i}').read_bytes()[:4996]==
            (d/f'RESTARTS/rng_state{i}').read_bytes()[:4996] for i in range(1,11))
    layout=native[0].split()[1] if style=='plain' else native[1].split()[1]
    return [layout,equal(rows(d/'DATA/copy_numbers_time.dat'),counts),int(same('final_coords.xyz')),
            int(rng),equal(rows(d/'DATA/observables_time.dat'),obs),*result]


if __name__=='__main__':
    group=os.environ['BODY_SET']
    style=os.environ['BODY_LABELS']
    cut=int(os.getenv('BODY_SPLIT','3'))
    assert cut in (1,3,5)
    with (root/'body.tsv').open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow('model case seed style cut layout counts xyz rng obs native from_cpp to_cpp'.split())
        for item in cases(group):
            row=[*item,style,cut,*run(*item,style,cut)]
            w.writerow(row)
            print(*row,flush=True)
            f.flush()
