"""Compare point edit sequences across serial, Rayon and deterministic MPI workers."""
import csv
from hashlib import sha256
import itertools
import os
from pathlib import Path
import socket
import subprocess
import sys
from point_inputs import prepare

models = {'plane': ('flat','combined'), 'axial': ('axial','axial_bulk','bulk_axial'),
          'sphere': ('sphere','dynamic'), 'offset': ('near_y','near_z')}
# Binary suffix, rank count, threads per rank, local contacts
layouts = {
    'serial': ('',0,1,False), 'rayon': ('-rayon',0,4,False),
    'mpi': ('-mpi',2,1,False), 'local': ('-mpi',4,1,True),
    'hybrid': ('-hybrid',2,2,True), 'threaded': ('-hybrid',1,4,True)
}
restart='restart.rsdat'


def fingerprint(path):
    return {p.relative_to(path).as_posix(): sha256(p.read_bytes()).hexdigest()
            for p in sorted(path.rglob('*')) if p.is_file()}


def signature(files):
    return sha256(''.join(f'{v}  {k}\n' for k,v in sorted(files.items())).encode()).hexdigest()


def scenarios(group):
    for mode in models[group]:
        cases=('parent','bound_parent') if mode=='dynamic' else ('history','release')
        for case,seed,order in itertools.product(cases,(1,2,7,123),('rate-first','add-first')):
            yield mode,case,seed,order


def launcher(work,scenario,folder,edits,options):
    records=[]
    artifacts={}

    def launch(label,engine,source,step,changes=edits,reference=None,export=False):
        suffix,n,threads,local=layouts[engine]
        env=dict(os.environ,RAYON_NUM_THREADS=str(threads),NERDSS_MPI_CONTACTS='4' if local else '0',
                 NERDSS_MPI_PROFILE='1',NERDSS_MPI_POLAR='0',NERDSS_MPI_BLOCKS='0')
        prefix=[]
        if n:
            prefix=['mpiexec','--host',socket.gethostname()+':4','--map-by',f'slot:PE={threads}',
                    '--bind-to','core','--mca','pml','ob1','--mca','btl',"self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),'-np',str(n)]
            for name in ('RAYON_NUM_THREADS','NERDSS_MPI_CONTACTS','NERDSS_MPI_PROFILE','NERDSS_MPI_POLAR','NERDSS_MPI_BLOCKS'):
                prefix+=['-x',name]
        command=[*prefix,work/'cargo/debug'/('nerdss-rs'+suffix),'-f','model.inp',*source,*options,
                 '--out',label,'--until',str(step)]
        for item in changes:
            command+=['-a',item]
        if local:
            command.append('--local-contacts')
        if export:
            command.append('--export-cpp')
        log=folder/(label+'.log')
        with log.open('w') as out:
            subprocess.run(command,cwd=folder,stdout=out,stderr=out,check=True,timeout=80,env=env)
        files=fingerprint(folder/label)
        if reference:
            other=artifacts[reference]
            assert files==other,(folder,label,reference,[k for k in files.keys()|other.keys() if files.get(k)!=other.get(k)])
        artifacts[label]=files
        lines=log.read_text().splitlines()
        contests=sum(line.startswith('contest ') for line in lines)
        edits_sent=sum(line.startswith('population_edits ') for line in lines)
        records.append([*scenario,label,engine,n,threads,int(local),step,len(changes),reference or '-',
                        len(files),signature(files),files[restart],contests,edits_sent])
        return ['-r',f'{label}/{restart}']

    return launch,records,artifacts


def run(work,scenario):
    mode,case,seed,order=scenario
    folder=work/'-'.join(map(str,scenario))
    offset=mode in models['offset']
    sphere=mode in models['sphere']
    dynamic=mode=='dynamic'
    shape=None if sphere else 'axial' if offset else mode
    edits=prepare(folder,case,order,sphere=sphere,dynamic=dynamic,constraint=shape)
    options=['--serial-neighbors']
    if offset:
        options=['--independent-fibers']
        txt=folder/'contact.txt'
        axis=38 if mode=='near_y' else 46
        rows=txt.read_text().splitlines()
        assert all(float(s[axis:axis+8])==0 for s in rows)
        txt.write_text(''.join(s[:axis]+'   0.125'+s[axis+8:]+'\n' for s in rows))
    start=3 if dynamic else 1
    cut=start+2
    launch,records,artifacts=launcher(work,scenario,folder,edits,options)
    inputs=['-s',str(seed),'-c','contact.txt']
    parent=launch('parent','serial',inputs,start,[])
    migrated=launch('initial','mpi',inputs,start,[],'parent')
    launch('direct','serial',parent,10)
    launch('parallel','rayon',migrated,10,reference='direct')
    launch('replica','mpi',parent,10,reference='direct')
    launch('owned','local',migrated,10,reference='direct')
    # Carry the live state through each prefix while changing execution mode.
    base=parent
    for i,engine in enumerate(('rayon','local','hybrid','mpi')):
        key='edit'+str(i)
        base=launch(key,'serial',base,start,edits[:i+1])
        migrated=launch('stage'+str(i),engine,migrated,start,edits[:i+1],key)
    launch('staged','hybrid',migrated,10,reference='direct')
    launch('split','serial',parent,cut,export=True)
    saved=launch('cut','local',migrated,cut,reference='split',export=True)
    launch('tail','serial',saved,10)
    launch('changed','hybrid',saved,10,reference='tail')
    launch('one','threaded',saved,10,reference='tail')
    assert artifacts['direct'][restart]==artifacts['tail'][restart]
    incoming=['--import-cpp','cut/restart.dat','--cpp-rng','cut/rng_state']
    launch('imported','serial',incoming,10)
    launch('return','hybrid',incoming,10,reference='imported')
    return records


def main(work,group):
    with (work/'workers.tsv').open('w') as out:
        writer=csv.writer(out,delimiter='\t',lineterminator='\n')
        writer.writerow(('mode case seed order part engine ranks threads local step changes reference '
                         'files full_sha256 restart_sha256 contests population_edits').split())
        for scenario in scenarios(group):
            rows=run(work,scenario)
            writer.writerows(rows)
            out.flush()
            print(*scenario,len(rows),sum(r[-2] for r in rows),sum(r[-1] for r in rows))


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=2:
        raise SystemExit('use point_workers.py WORK')
    main(Path(sys.argv[1]),os.environ['POINT_SET'])
