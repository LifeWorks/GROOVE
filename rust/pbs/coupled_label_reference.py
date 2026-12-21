"""Independent controls for free and release-triggered changes of one point."""
import csv
from pathlib import Path
import re
import shutil
import subprocess
import sys

src=Path(sys.argv[1])/'model-coupled'
root=Path.cwd()
modes={
    'release':('0','1e10','0',1),
    'retry':('1e10','0','0',1),
    'free':('0','1e10','1e10',-20),
    'slow':('3e6','3e6','1e6',1),
    'busy':('1e6','1e7','1e6',1),
}


def run(kind, direction, style, seed):
    case=f'{kind}-{direction}-{style}-{seed}'
    folder=root/case
    folder.mkdir()
    off,coupled,independent,x=modes[kind]
    for file in ('A.mol','B.mol'):
        shutil.copy(src/file,folder)
    text=(src/'parms.inp').read_text().replace('A : 12','A : 1').replace('B : 4','B : 1')
    if direction=='down':
        text=text.replace('s~U','s~Q').replace('s~P','s~U').replace('s~Q','s~P')
    for key,v in [('offRatekb',off),('kcat',coupled),('rate',independent),('onRate3Dka','1e10')]:
        text,n=re.subn(rf'    {key} = .*',f'    {key} = {v}',text)
        assert n==1
    if style!='single':
        name='bound' if style=='separate' else 'events'
        text=text.replace('    coupledRxnLabel',f'    observeLabel = {name}\n    coupledRxnLabel')
    text=text.replace('    rxnLabel = change','    rxnLabel = change\n    observeLabel = events')
    (folder/'parms.inp').write_text(text)
    coords=''.join(f'ATOM  {i:5} COM  {name:>3}  {i:4}    {pos:8.3f}{0:8.3f}{0:8.3f}\n'
                   for i,(name,pos) in enumerate([('A',-x),('B',x)],1))
    (folder/'initial.txt').write_text(coords)
    with (folder/'cpp.log').open('w') as log:
        rc=subprocess.run([root/'cpp','-f','parms.inp','-c','initial.txt','-s',str(seed)],
                          cwd=folder,timeout=30,stdout=log,stderr=log).returncode
    if rc:
        return [case,kind,direction,style,seed,rc,'-','-','-','-']
    def read(file):
        with (folder/'DATA'/file).open() as f:
            rows=list(csv.reader(f))
        assert rows[-1]==rows[-2]
        return rows[:-1]
    obs=read('observables_time.dat')
    cnt=read('copy_numbers_time.dat')
    assert len(cnt)==12 and len(obs)==11+int(len(obs[0])==2)
    for i,(row,sample) in enumerate(zip(cnt[2:],obs[-10:]),1):
        assert row[0]==sample[0] and (folder/'RESTARTS'/f'restart{i}.dat').is_file()
        samples.writerow([case,i,row[0],','.join(row[1:]),','.join(sample[1:])])
    return [case,kind,direction,style,seed,rc,','.join(cnt[0][1:]),','.join(obs[0][1:]),
            ','.join(obs[-10][1:]),','.join(obs[-1][1:])]


with Path('reference.tsv').open('w') as out, Path('samples.tsv').open('w') as raw:
    writer=csv.writer(out,delimiter='\t',lineterminator='\n')
    samples=csv.writer(raw,delimiter='\t',lineterminator='\n')
    writer.writerow('case name direction style seed exit types labels first last'.split())
    samples.writerow('case step time counts labels'.split())
    records=[]
    for kind in modes:
        for direction in ('up','down'):
            for style in ('single','separate','shared'):
                for seed in (1,3,123,207):
                    result=run(kind,direction,style,seed)
                    records.append(result)
                    writer.writerow(result)
                    out.flush()
    assert len(records)==120 and all(r[5]==0 for r in records)
