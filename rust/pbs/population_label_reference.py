"""Read population observables from the established unmodified serial executable."""
import csv
from pathlib import Path
import re
import shutil
import subprocess
import sys

src = Path(sys.argv[1])
root = Path.cwd()
gui = ('source', 'sink', 'parent')
independent = ('growth', 'reuse', 'empty', 'zero')


def run(name, style, seed):
    folder = root/f'{name}-{style}-{seed}'
    folder.mkdir()
    source = src/(('model-' if name in gui else 'independent-')+name)
    for path in source.glob('*.mol'):
        shutil.copy(path,folder)
    text = (source/('parms.inp' if name in gui else 'model.inp')).read_text()
    text = re.sub(r'restartWrite = \d+', 'restartWrite = 1', text)
    labels = iter(['copies','copies'] if style=='shared' else ['made','lost'])
    if style == 'separate' and name == 'sink':
        labels = iter(['lost'])
    text = re.sub(r'    (onRate3Dka|rate) = ', lambda m: '    observeLabel = '+next(labels)+'\n'+m[0], text)
    (folder/'parms.inp').write_text(text)
    with (folder/'cpp.log').open('w') as log:
        status = subprocess.run([root/'cpp','-f','parms.inp','-s', str(seed)],
                                cwd=folder,stdout=log,stderr=log,timeout=30).returncode
    assert status == 0, folder
    def read(name):
        with (folder/'DATA'/name).open() as f:
            data = list(csv.reader(f))
        assert data[-1] == data[-2]
        return data[:-1]
    counts = read('copy_numbers_time.dat')
    obs = read('observables_time.dat')
    initial = int(counts[1][2 if name=='parent' else 1])
    values = [int(r[2 if name=='parent' else 1]) for r in counts[1:]]
    end = len(values)-1
    assert len(obs) in (end+1, end+2)
    assert (folder/'RESTARTS'/f'restart{end}.dat').is_file()
    for i, (series, sample) in enumerate(zip(counts[2:],obs[-end:]),1):
        assert series[0] == sample[0]
        row = dict(zip(obs[0][1:], map(int, sample[1:])))
        count = row['made']+row['lost']-initial if len(row)==2 else sum(row.values())
        trace.writerow([folder.name,i,values[i],sample[0],sample[1],sample[2] if len(sample)>2 else "-"])
        if values[i] != count:
            print('difference', folder.name, i, count, values[i])
    return [folder.name, name, style, seed, end, initial, min(values), max(values),
            ','.join(obs[0][1:]), ','.join(obs[-1][1:])]


with Path('reference.tsv').open('w') as out, Path('samples.tsv').open('w') as raw:
    write = csv.writer(out,delimiter='\t',lineterminator='\n')
    trace = csv.writer(raw,delimiter='\t',lineterminator='\n')
    write.writerow('case name style seed end initial min max labels final'.split())
    trace.writerow('case step copies time first second'.split())
    for name in (*gui,*independent):
        for style in (['separate'] if name in gui else ['shared','separate']):
            for seed in (1,3,123,207):
                write.writerow(run(name,style,seed))
                out.flush()
