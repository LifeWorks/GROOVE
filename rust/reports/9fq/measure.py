"""Rebuild deterministic worker comparisons including per-product sampling order."""
import csv
import io
from hashlib import sha256
from pathlib import Path
import sys

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'pbs'))
from point_workers import layouts,scenarios,signature,fingerprint

revision='f10c0272eb38c99e760ae2bb759486a76328a064'
sources={'plane':318074,'axial':318075,'sphere':318076,'offset':318077}
prefixes={'sphere':317965,'dynamic':317966,'axial':318044,'axial_bulk':318045,'bulk_axial':318046,'combined':318047}
fields=['mode','case','seed','order']
parts=('parent initial direct parallel replica owned edit0 stage0 edit1 stage1 edit2 stage2 '
       'edit3 stage3 staged split cut tail changed one imported return').split()
engines=('serial mpi serial rayon mpi local serial rayon serial local serial hybrid serial mpi '
         'hybrid serial local serial hybrid threaded serial hybrid').split()
references={k:'direct' for k in ('parallel','replica','owned','staged')}
references.update({'initial':'parent','cut':'split','changed':'tail','one':'tail','return':'imported'})
references.update({f'stage{i}':f'edit{i}' for i in range(4)})


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def canonical(path):
    # The serial format groups edges by product. Within each release
    # population the original insertion order must be preserved exactly.
    header,meta,mt,*data=path.read_bytes().splitlines()
    assert header.startswith(b'NERDSS-RS 13 ')
    _,step,n,_,_,edges,_,_=map(int,meta.split())
    assert step==10
    kinds={int(row.split()[0]):int(row.split()[1]) for row in data[:n]}
    def product(row):
        a,site,b,other=map(int,row.split())
        assert site==other==0
        return tuple(sorted([kinds[a],kinds[b]]))
    ordered=sorted(data[n:n+edges],key=product)
    return [meta,mt,*data[:n],*ordered,*data[n+edges:]]


def compare(folder):
    a,b=folder/'tail',folder/'imported'
    files=fingerprint(a)
    other=fingerprint(b)
    delta=[name for name in sorted(files.keys()|other.keys()) if files.get(name)!=other.get(name)]
    if delta and delta!=['restart.rsdat']:
        return 'files'
    if delta:
        if canonical(a/'restart.rsdat')==canonical(b/'restart.rsdat'):
            return 'grouping'
        return 'state'
    return 'exact'


def completed(root,n):
    job=root/f'{n}.bcm11'
    log=(job/'job.log').read_text()
    assert log.startswith('Testing '+revision+'\n') and log.endswith('exit=0\n')
    return job


def prefix_map():
    old={}
    for stage in ['9fm','9fo']:
        for r in read(here.parent/stage/'prefixes.tsv'):
            old[int(r['job']),r['case'],r['seed'],r['order']]=r
    return old


def measure(root):
    prior=prefix_map()
    yield ('job mode case seed order segments paired files contests population_edits '
           'native_vs_import original edits_sha256 direct_sha256 tail_sha256 imported_sha256 all_sha256').split()
    for group,n in sources.items():
        job=completed(root,n)
        rows=iter(read(job/'workers.tsv'))
        for scenario in scenarios(group):
            key=tuple(map(str,scenario))
            mode,*case=key
            folder=job/'-'.join(key)
            sets={}
            contests=edits=compared=0
            for part,engine in zip(parts,engines):
                r=next(rows)
                assert tuple(r[x] for x in fields)==key
                assert r['part']==part and r['engine']==engine
                assert tuple(int(r[x]) for x in ('ranks','threads','local'))==layouts[engine][1:]
                expected=references.get(part,'-')
                assert r['reference']==expected
                files=fingerprint(folder/part)
                assert int(r['files'])==len(files)
                assert signature(files)==r['full_sha256'] and files['restart.rsdat']==r['restart_sha256']
                if expected!='-':
                    assert files==sets[expected]
                    compared+=len(files)
                sets[part]=files
                log=(folder/(part+'.log')).read_text().splitlines()
                for label in ['contest','population_edits']:
                    values=[ln.split() for ln in log if ln.startswith(label+' ')]
                    if label=='contest':
                        assert len(values)==int(r['contests'])
                        contests+=len(values)
                    else:
                        assert len(values)==int(r['population_edits'])
                        edits+=len(values)
            def state(k):
                return sets[k]['restart.rsdat']
            assert state('direct')==state('tail')
            prefix={f'edit{i}':state(f'edit{i}') for i in range(4)}
            assert len(set(prefix.values()))==4
            if mode in prefixes:
                base=prior[(prefixes[mode],*case)]
                assert all(base[k]==v for k,v in prefix.items())
                assert base['final']==state('direct')
            yield [n,*scenario,len(sets),len(references),compared,contests,edits,compare(folder),
                   prefixes.get(mode,'-'),signature(prefix),state('direct'),signature(sets['tail']),
                   signature(sets['imported']),signature({k:signature(v) for k,v in sets.items()})]
        assert next(rows,None) is None
        print(group,n,'checked',flush=True)
    for n,table,dest in [(318078,'point_add','9fm/point_add'),(318079,'dynamic_add','9fm/dynamic_add'),
                         (318080,'point_add','9fo/fixed')]:
        job=completed(root,n)
        assert (job/(table+'.tsv')).read_bytes()==(here.parent/(dest+'.tsv')).read_bytes()


def table(root):
    out=io.StringIO()
    csv.writer(out,delimiter='\t',lineterminator='\n').writerows(measure(root))
    return out.getvalue()


if __name__=='__main__':
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit('use measure.py target/pbs OUTPUT')
    (Path(sys.argv[2])/'workers.tsv').write_text(table(Path(sys.argv[1])))
