"""Deterministic counters and interleaved serial IDs when changing worker layouts."""
import csv
import itertools
import os
from pathlib import Path
import sys
from point_workers import launcher, restart


def scenarios(group):
    if group=='rigid_release':
        for site,mode,rate,scheme in itertools.product('cq',['free','catalytic'],['0','1e6','1e10'],['shared','distinct']):
            yield site,mode,rate,scheme
    elif group=='rigid_edits':
        yield from itertools.product(['box','sphere'],['mixed','state'],[17,123],['shared','distinct','overlap'])
    elif group=='rigid_transfer':
        yield from itertools.product(['enter','exit'],[1,5],[123,832],['switch_first','switch_pair','switch_reverse'])
    elif group=='rigid_transit':
        yield from itertools.product(['point','arm','rod','center','tip'],['closed','both'],[2,17,832],['given'])
    else:
        raise ValueError(group)


def inputs(folder,group,scenario):
    options=[]
    edits=[]
    coords='coords'
    a,b,c,d=scenario
    seed=c
    if group=='rigid_release':
        import state_binding
        seed=123
        state_binding.prepare(folder,a,c,'reverse' if a=='q' else 'forward',b,(a,c),d,
                              before=b=='catalytic',returning=a=='q')
        options=['--serial-neighbors']
    elif group=='rigid_edits':
        import rigid_sequence
        folder.mkdir()
        rigid_sequence.inputs(folder,a,b,12,'keep' if c==123 else 'reopen',d)
        edits=['ac','D','ad','E','last']
        options=['--serial-neighbors']
    elif group=='rigid_transfer':
        import compartment_states
        folder.mkdir()
        compartment_states.prepare(folder,a,'alternate',b,layout=d,switches=True)
    else:
        import compartment_transit
        compartment_transit.prepare(folder,a,b)
        coords='initial.txt'
    return ['-s',str(seed),'-c',coords],edits,options


def run(work,group,scenario):
    folder=work/'-'.join(map(str,scenario))
    source,edits,options=inputs(folder,group,scenario)
    launch,records,files=launcher(work,scenario,folder,edits,options)
    cut=3
    moved=source
    if edits:
        source=launch('parent','serial',source,1,[])
        moved=launch('first','mpi',moved,1,[],'parent')
        current=source
        for i,engine in enumerate(('rayon','local','hybrid','mpi','threaded')):
            label='edit'+str(i)
            current=launch(label,'serial',current,1,edits[:i+1])
            moved=launch('stage'+str(i),engine,moved,1,edits[:i+1],label)
        cut=6
    launch('direct','serial',source,10)
    for engine in ['rayon','mpi','local','hybrid']:
        launch('full_'+engine,engine,moved,10,reference='direct')
    launch('split','serial',source,cut,export=True)
    saved=launch('cut','local',moved,cut,reference='split',export=True)
    launch('tail','serial',saved,10)
    for engine in ['hybrid','threaded','rayon']:
        launch('tail_'+engine,engine,saved,10,reference='tail')
    assert files['direct'][restart]==files['tail'][restart]
    incoming=['--import-cpp','cut/restart.dat','--cpp-rng','cut/rng_state']
    launch('imported','serial',incoming,10)
    launch('return','hybrid',incoming,10,reference='imported')
    for name in ['rng_state','final_coords.xyz','copy_numbers_time.dat','observables_time.dat']:
        assert files['tail'][name]==files['imported'][name],(folder,name)
    return records


def main(work,group):
    with (work/'rigid_workers.tsv').open('w') as out:
        writer=csv.writer(out,delimiter='\t',lineterminator='\n')
        writer.writerow(('family variant input schedule part engine ranks threads local step changes reference '
                         'files full_sha256 restart_sha256 contests population_edits').split())
        for scenario in scenarios(group):
            rows=run(work,group,scenario)
            writer.writerows(rows)
            out.flush()
            print(*scenario,len(rows),flush=True)


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=2:
        raise SystemExit('use rigid_workers.py WORK')
    main(Path(sys.argv[1]),os.environ['POINT_SET'])
