"""Collect the common P0–P11 regression with exact source, package and history checks."""
from hashlib import sha256
from pathlib import Path
import csv
import re
import shutil
import subprocess
import sys

reports = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(reports/'9cu'))
import affinity


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def save(path,keys,entries):
    with path.open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(keys.split())
        w.writerows(entries)


def digest(path):
    h=sha256()
    with path.open('rb') as f:
        for block in iter(lambda:f.read(1024*1024),b''):
            h.update(block)
    return h.hexdigest()


def files_at(revision,manifest):
    names={}
    for line in manifest.read_text().splitlines():
        checksum,path=line.split('  ./',1)
        assert path not in names
        names[path]=checksum
    required=subprocess.check_output(['git','ls-tree','-r','--name-only',revision,'rust/src'])
    assert set(required.decode().splitlines())<=set(names)
    data=''.join(f'{revision}:{p}\n' for p in names).encode()
    blob=subprocess.check_output(['git','cat-file','--batch'],input=data)
    cursor=0
    for k,value in names.items():
        mark=blob.index(b'\n',cursor)
        _,kind,size=blob[cursor:mark].split()
        assert kind==b'blob'
        stop=mark+1+int(size)
        assert sha256(blob[mark+1:stop]).hexdigest()==value,k
        cursor=stop+1
    assert cursor==len(blob)
    return len(names)


def jobs(root,out):
    rows=read(out/'queue.tsv')
    table={r['test']:r for r in rows}
    assert len(rows)==len(table)==len({r['job'] for r in rows})
    assert all(re.fullmatch(r'[0-9]+',r['job']) for r in rows)
    opts={name:dict(k.split('=',1) for k in row['variables'].split(',')) for name,row in table.items()}
    rev,={v['REVISION'] for v in opts.values() if 'REVISION' in v}
    assert re.fullmatch('[0-9a-f]{40}',rev)
    paths={k:root/(r['job']+'.bcm11') for k,r in table.items()}
    assert opts['continuation']=={'SERIAL_PACKAGE':paths['package'].name}
    assert opts['downstream']['LONG_JOB']==paths['continuation'].name
    assert opts['consumers']['PACKAGE_JOB']==paths['package'].name
    return rev,paths


def collect(root,out,old_root=None):
    rev,paths=jobs(root,out)
    print('Testing',rev)
    old=[r for f in ['jobs','supplement'] for r in read(reports/'9cv'/(f+'.tsv'))]
    assert len(old)==44
    initial={r['test']:(old_root or root)/(r['job']+'.bcm11') for r in old}
    controls=[]
    for n in [*initial,'serial_ci']:
        actual='space_retry' if n=='space' and 'space_retry' in paths else n
        job=paths[actual]
        log=(job/'job.log').read_text().splitlines()
        assert any(rev in s for s in log[:12]),(n,log[:4])
        assert log[-1]=='exit=0' or (n=='downstream' and log[-1]=='exit=1' and 'history_compare_join' in paths),n
        count=sum(int(s.split()[3]) for s in log if s.startswith('test result: ok.'))
        controls.append([n,job.name,log[-1],count])
        if n=='serial_offline':
            assert 'Offline serial build and native continuation passed' in log
    save(out/'core.tsv','test job outcome tests',controls)
    with (out/'packages.sha256').open('w') as f:
        for key in ('thread_package','package'):
            archive,=paths[key].glob('*.tar.gz')
            value=digest(archive)
            assert value==(archive.parent/(archive.name+'.sha256')).read_text().split()[0]
            assert rev[:12] in archive.name
            print(value,archive.name,sep='  ',file=f)
    for name in ('suite','secondary','rayon'):
        job=paths[name]
        if name!='rayon':
            manifest=out/(name+'.sha256')
            shutil.copyfile(job/'manifest.sha256',manifest)
            print(name,files_at(rev,manifest),'exact files')
        shutil.copyfile(job/'results.tsv',out/(name+'.tsv'))
        prior=read(reports/'9cr'/(name+'.tsv'))
        result=read(out/(name+'.tsv'))
        assert len(result)==len(prior) and [r['input'] for r in prior]==[r['input'] for r in result]
        print(name,len(result),'rows, same as 9cr',result==prior)
    for name in ('traffic','exchange','collectives'):
        shutil.copyfile(paths['shards']/(name+'.tsv'),out/(name+'.tsv'))
    shutil.copyfile(paths['neighbors']/'idle.tsv',out/'idle.tsv')
    subprocess.run([sys.executable,'-B',reports/'9cv/exchange.py','--report',out,'--capture',root],check=True)
    timings=out/'timings.tsv'
    shutil.copyfile(paths['domain_scale']/'timings.tsv',timings)
    affinity.check(paths['domain_scale'],True,out)
    result=subprocess.check_output([sys.executable,'-B',reports/'9cl/scaling.py',timings])
    (out/'scaling.tsv').write_bytes(result)
    for key in (1,2,4):
        p=paths['domain_physics']/f'metrics-{key}.tsv'
        assert digest(p)==digest(reports/'9cl/metrics.tsv'),p
    assert digest(paths['domain_physics']/'intervals.tsv')==digest(reports/'9cl/intervals.tsv')
    for key,dest in [('continuation','continuation'),('downstream','downstream')]:
        shutil.copyfile(paths[key]/'results.tsv',out/(dest+'.tsv'))
    proof=paths['history_compare_join']
    text=(proof/'job.log').read_text().splitlines()
    assert text[-1]=='exit=0' and 'Testing '+rev in text
    assert 'Continuation '+paths['continuation'].name in text
    for key in ('psf','weights','segments','pivots'):
        shutil.copyfile(proof/(key+'.tsv'),out/(key+'.tsv'))
    for key in ('downstream','psf'):
        assert digest(out/(key+'.tsv'))==digest(initial['downstream']/('results.tsv' if key=='downstream' else 'psf.tsv'))
    tables=[]
    for name,old_dir in initial.items():
        if name in ('downstream','continuation','suite','secondary','rayon','domain_scale'):
            continue
        new_dir=paths.get('space_retry',paths[name]) if name=='space' else paths[name]
        for path in sorted(old_dir.glob('*.tsv')):
            if path.name in ('traffic.tsv','exchange.tsv','collectives.tsv','idle.tsv'):
                continue
            new=new_dir/path.name
            a=digest(path)
            b=digest(new) if new.is_file() else '-'
            tables.append([name,path.name,a,b,int(a==b)])
            if a!=b:
                print('Review table',name,path.name)
    if old_root:
        assert len(tables)==62
    save(out/'baseline.tsv','test file previous current same',tables)
    print('Common tables',len(tables),'byte-identical',sum(r[-1] for r in tables))


if __name__=='__main__':
    if not __debug__ or len(sys.argv) not in (3,4):
        raise SystemExit('use measure.py target/pbs OUTPUT [RESTORED_9CV]')
    collect(*map(Path,sys.argv[1:]))
