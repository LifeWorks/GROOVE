"""Read point birth and removal labels independently of the Rust writer."""
import csv
from pathlib import Path
import subprocess

root = Path.cwd()
fixtures = root/'source/rust/tests/fixtures'
kinds = ('free','bound','sink','cycle','attached','coupled','slow','never')


def prepare(folder, name, style):
    bound = name in ('bound','attached','coupled','slow','never')
    template = 'bound_parent' if bound else 'parent'
    text = (fixtures/'turnover'/f'{template}.inp').read_text().replace('RNA','C')
    text = text.replace('restartWrite = 10','restartWrite = 1\n    RNGwrite = 1\n    checkPoint = 1')
    for kind in ('A','R','C'):
        base = 'A' if kind=='C' else kind
        mol = (fixtures/'pair'/f'{base}.mol').read_text()
        (folder/f'{kind}.mol').write_text(mol.replace(f'Name    = {base}',f'Name    = {kind}'))
    points = [('A',-1 if bound else -80), ('R',1 if bound else 80)]
    if name in ('sink','cycle','attached'):
        points.append(('C',180))
        text = text.replace('C : 0','C : 1')
    coords = ''.join(f'ATOM  {i:5} COM  {kind:>3}  {i:4}    {x:8.3f}{0:8.3f}{0:8.3f}\n'
                     for i, (kind,x) in enumerate(points,1))
    (folder/'initial.txt').write_text(coords)
    text, final = text.split('    assocAngles = [nan,nan,nan,nan,nan]\n')
    text+='    assocAngles = [nan,nan,nan,nan,nan]\n'
    if style!='single':
        text+='    observeLabel = '+('net' if style=='shared' else 'bound')+'\n'
    add = 'made' if style=='separate' else 'net'
    remove = 'lost' if style=='separate' else 'net'
    if name in ('coupled','slow','never'):
        kcat = {'coupled':'1e9','slow':'25000','never':'0'}[name]
        if name=='never':
            text=text.replace('offRatekb = 0','offRatekb = 1e9')
        text+=f'    coupledRxnLabel = gone\n    kcat = {kcat}\n'
        text+=f'    A(a) -> NULL\n    rate = 0\n    rxnLabel = gone\n    observeLabel = {remove}\n'
    else:
        if name!='sink':
            text+=final.split('end reactions')[0]+f'    observeLabel = {add}\n'
        if name in ('sink','cycle','attached'):
            text+=f'    C(a) -> NULL\n    rate = 1e9\n    observeLabel = {remove}\n'
    (folder/'parms.inp').write_text(text+'end reactions\n')


def record(name, style, seed):
    case=f'{name}-{style}-{seed}'
    folder=root/case
    folder.mkdir()
    prepare(folder,name,style)
    with (folder/'cpp.log').open('w') as log:
        rc=subprocess.run([root/'cpp','-f','parms.inp','-c','initial.txt','-s',str(seed)],
                          cwd=folder,stdout=log,stderr=log,timeout=30).returncode
    if rc:
        return [case,name,style,seed,rc,*['-']*4]
    def read(file):
        with (folder/'DATA'/file).open() as f:
            rows=list(csv.reader(f))
        assert rows[-1]==rows[-2]
        return rows[:-1]
    obs=read('observables_time.dat')
    counts=read('copy_numbers_time.dat')
    assert len(counts)==12 and len(obs)==11+int(len(obs[0])==2)
    for i,(row,sample) in enumerate(zip(counts[2:],obs[-10:]),1):
        assert row[0]==sample[0] and (folder/'RESTARTS'/f'restart{i}.dat').is_file()
        samples.writerow([case,i,row[0],','.join(row[1:]),','.join(sample[1:])])
    return [case,name,style,seed,rc,','.join(counts[0][1:]),','.join(obs[0][1:]),
            ','.join(obs[-10][1:]),','.join(obs[-1][1:])]


with Path('reference.tsv').open('w') as out, Path('samples.tsv').open('w') as raw:
    writer=csv.writer(out,delimiter='\t',lineterminator='\n')
    samples=csv.writer(raw,delimiter='\t',lineterminator='\n')
    writer.writerow('case name style seed exit types labels first last'.split())
    samples.writerow('case step time counts labels'.split())
    records=[]
    for name in kinds:
        for style in ('single','separate','shared'):
            for seed in (1,3,123,207):
                result=record(name,style,seed)
                records.append(result)
                writer.writerow(result)
                out.flush()
    assert len(records)==96 and all(r[4]==0 for r in records)
