"""Independent one-site changes combined with a source, sink or a free parent."""
import csv
from pathlib import Path
import subprocess
import sys

root=Path.cwd()
src=Path(sys.argv[1])
base=src/'model-switch'
edits={
    'source':[('NULL -> A(s)',15,'made')],
    'sink':[('A(s) -> NULL',2e6,'lost')],
    'both':[('NULL -> A(s)',15,'made'),('A(s) -> NULL',2e6,'lost')],
    'parent':[('B(s~U) -> B(s~U) + A(s)',1e6,'made')],
    'birthU':[('NULL -> B(s~U)',15,'made')],
    'birthP':[('NULL -> B(s~P)',15,'made')],
    'lossU':[('B(s~U) -> NULL',2e6,'lost')],
    'lossP':[('B(s~P) -> NULL',2e6,'lost')],
}
styles=('events','separate','shared','first')


def run(kind,style,seed):
    name=f'{kind}-{style}-{seed}'
    folder=root/name
    folder.mkdir()
    for file in ('A.mol','B.mol'):
        text=(src/'model-coupled'/file).read_text().replace('countTransition = True','countTransition = False')
        (folder/file).write_text(text)
    text=(base/'parms.inp').read_text().split('start reactions')[0]
    text=text.replace('    B : 12','    A : 5\n    B : 12')
    change=('B(s~U) -> B(s~P)',1.5e6,'changes')
    reactions=edits[kind]+[change] if style=='first' else [change,*edits[kind]]
    text+='start reactions\n'
    for expr,rate,label in reactions:
        text+=f'    {expr}\n    rate = {rate:g}\n'
        if style=='events' and label!='changes':
            continue
        if style in ('shared','first'):
            label='net'
        text+=f'    observeLabel = {label}\n'
    (folder/'parms.inp').write_text(text+'end reactions\n')
    with (folder/'cpp.log').open('w') as f:
        rc=subprocess.run([root/'cpp','-f','parms.inp','-s',str(seed)],cwd=folder,timeout=30,stdout=f,stderr=f).returncode
    result=[name,kind,style,seed,rc]
    if rc:
        return [*result,'-','-','-','-']
    def read(file):
        with (folder/'DATA'/file).open() as stream:
            rows=list(csv.reader(stream))
        assert rows[-1]==rows[-2],(name,file)
        return rows[:-1]
    counts=read('copy_numbers_time.dat')
    labels=read('observables_time.dat')
    assert len(counts)==12 and len(labels)==11+int(len(labels[0])==2)
    for i,(cnt,obs) in enumerate(zip(counts[2:],labels[-10:]),1):
        assert cnt[0]==obs[0] and (folder/'RESTARTS'/f'restart{i}.dat').is_file()
        samples.writerow([name,i,cnt[0],','.join(cnt[1:]),','.join(obs[1:])])
    return [*result,','.join(counts[0][1:]),','.join(labels[0][1:]),','.join(labels[-10][1:]),','.join(labels[-1][1:])]


with Path('reference.tsv').open('w') as out, Path('samples.tsv').open('w') as raw:
    writer=csv.writer(out,delimiter='\t',lineterminator='\n')
    samples=csv.writer(raw,delimiter='\t',lineterminator='\n')
    writer.writerow('case name style seed exit types labels first last'.split())
    samples.writerow('case step time counts labels'.split())
    cases=[]
    for kind in edits:
        for style in styles:
            for seed in (1,3,123,207):
                row=run(kind,style,seed)
                writer.writerow(row)
                cases.append(row)
                out.flush()
    assert len(cases)==128
    print('completed serial cases',sum(r[4]==0 for r in cases))
