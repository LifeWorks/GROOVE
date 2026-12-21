"""Check rigid edit stages and independently align native and serial frames."""
from csv import DictReader, reader
from hashlib import sha256
from itertools import product
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
solver = '4f6a4162b1f80b361072a3ec4498fa33a5c5ccaf'
earlier = '372df84e3dacb317278f4ab18e47094e27d5909c'
stopped = '3d13cb17e6399dc7f7f932cc2d4400cfa6a0cf70'
fixed_grid = 'f95108985949e27e51e6c8268bb4ca715ed1fafe'
widths = dict(two=11,three=12,mixed=18,all=26,state=17)
hashes = {
    'conditional_edits':'f690389d946531cb5785f9cda57145f7a2d100071844bc6ddc6e50e429e57b79',
    'rigid_rates':'d075eb287fec40b5cc0b71af2c05bc9c864311cdcdfbcbc32ccba12180adda02',
}


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def table(name):
    file = here/(name+'.tsv')
    assert digest(file)==hashes[name]
    with file.open() as f:
        data = list(DictReader(f,delimiter='\t'))
    conditional = name=='conditional_edits'
    kinds = widths if conditional else ['2','4','7']
    cases = ['stop','keep','reopen','retune','repeat'] if conditional else ['fast','macro','reopen','release']
    seeds = ['17','123'] if conditional else ['1','17','123','832']
    missing = set(product(('box','sphere'),kinds,seeds,cases))
    bound = cycles = history = 0
    for row in data:
        missing.remove(tuple(row[k] for k in ('boundary','sites','seed','case')))
        assert row['staged']==row['resume']=='1'
        assert all(row[k]=='ok' for k in ('foreign','edited','marked','immediate','later'))
        assert re.fullmatch('[0-9a-f]{64}',row['sha256'])
        base = {'two':'6','2':'5'}.get(row['sites'],'7')
        assert row['cut']==base
        if conditional:
            joined = row['seed']=='123'
            assert row['middle']=='39'
            assert row['zero']==(base if joined and row['case']=='stop' else '39')
            trace = '0000000000' if not joined else ('1111111111' if row['case'] in ['keep','retune'] else '1233333333')
            assert row['bonds']==trace
        else:
            assert row['zero']==row['middle']==('39' if row['case'] in ('fast','macro') else base)
            assert row['bonds'] in ['0000000000','1000000000','0101010101']
            if row['bonds'][0]=='1':
                bound+=1
                assert row['case']=='release'
            if row['bonds'][1]=='1':
                cycles+=1
                assert row['case'] in ('fast','reopen')
        history += (row['zero']=='39') + (row['middle']=='39')
    assert not missing
    assert (bound,cycles,history)==((0,0,190) if conditional else (15,6,96))
    print(name, len(data), 'cases,', history, 'v39 checkpoints,',2*len(data),'native and',5*len(data),'serial continuations')
    return data


def job(root, n, rev=solver, count=0, exit_status=0):
    d = root/f'{n}.bcm11'
    log = (d/'job.log').read_text()
    assert log.startswith('Testing '+rev+'\n') and log.endswith(f'exit={exit_status}\n'),n
    if count:
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==count,n
    return d


def rows(d):
    with (d/'copy_numbers_time.dat').open() as f:
        labels,*data = reader(f)
    return labels, [line[1:] for line in data]


def poses(d, width):
    lines = (d/'trajectory.xyz').read_bytes().splitlines()
    assert len(lines)%width==0
    result = {}
    for i in range(0,len(lines),width):
        assert int(lines[i])==width-2
        step = int(lines[i+1].split()[-1])
        frame = lines[i+2:i+width]
        assert step not in result or (step==10 and frame==result[10])
        result[step] = frame
    return result


def check_case(folder, row):
    path = folder/'-'.join(row[k] for k in ('boundary','sites','seed','case'))
    baseline = path/'full'
    for name in ['full','staged','resume']:
        assert digest(path/name/'restart.rsdat')==row['sha256']
    for name in ['middle','zero','cut']:
        archive = (path/name/'restart.rsdat').read_text().splitlines()
        assert archive[0].split()[1]==row[name]
        text = (path/name/'restart.dat').read_text()
        marker = re.search(r' BR1 (\d+) (\d+)\s*$',text,re.M)
        assert marker and marker[1]==archive[1].split()[0]
        assert (marker[1]!=marker[2])==(row[name]=='39')
    if row['case']=='repeat':
        assert 'ambiguous rigid rate history' in (path/'ambiguous.log').read_text()
    width = widths[row['sites']] if row['sites'] in widths else 2*int(row['sites'])+4
    header,expected = rows(baseline)
    trace = ''.join(str(sum(map(int,line[-3:]))) if row['sites'] in widths else line[-1] for line in expected)
    assert trace==row['bonds']
    xyz = poses(baseline,width)
    assert sorted(xyz)==list(range(1,11))
    for label in ['foreign','edited','marked','immediate','later','staged','resume']:
        first = 4 if label in ('later','resume') else 1
        cpp = label in ('immediate','later')
        d = path/label
        output = d/'DATA' if cpp else d
        labels,actual = rows(output)
        assert labels==header and actual==expected[first-1:]+([expected[-1]] if cpp else [])
        assert poses(output,width)=={i:xyz[i] for i in range(first+cpp,11)}
        assert digest(output/'final_coords.xyz')==digest(baseline/'final_coords.xyz')
        for i in range(first+1,11):
            rng = f'RESTARTS/rng_state{i}'
            raw = (d/rng).read_bytes()
            assert len(raw)>=4996 and raw[:4996]==(baseline/rng).read_bytes()[:4996]


def verify(root, tables):
    run = root/'317526.bcm11'
    log = (run/'job.log').read_text()
    assert log.splitlines()[1]==solver and log.endswith("exit=0\n")
    assert '--cpp-stage 0' in log and ' BR1 ' in (run/'DATA/restart.dat').read_text()
    assert [sum(map(int,line[-3:])) for line in rows(run/'DATA')[1]]==[1,2]
    for number, rev, total in [(317504,earlier,645),(317513,stopped,646),(317522,solver,647)]:
        job(root,number,rev,total)
        job(root,number+1,rev,total-89)
    # Retuning only one member of two overlapping alternatives is ambiguous.
    failed = job(root,317511,stopped,exit_status=1)
    assert 'ambiguous site conditions' in (failed/'box-two-123-retune/middle.log').read_text()
    for n,rev,file,expected in [
        (317506,earlier,'conditional_join','ad975cac5348a47a23496295a1476259c20420d0c37106a84d3706a27f15e69e'),
        (317507,earlier,'join_history','3e1ce020f632a892ecab0858e6a32aa376115c2fd38fe893a68866eec27a8823'),
        (317508,earlier,'macro_rates','2babe2a8de312737c1ed0fcaa4abf48e2e96347f132aa06f4da84470c3f06f14'),
        (317509,earlier,'wide_rates','6f1f2f9c4d7fe5b80e3a97954bbf9f20b4a02ee5bef0f6f4346df6cc2d2a8f5a'),
        (317510,'06c6b54fd45640aea0d200d947ed3029880d43b0','rigid_rates','194359cb84dbf5341a339ac64873d6ab49f157822551468471578c5449e9108a'),
        (317517,fixed_grid,'conditional_edits','e0ec23ca59a7916ed14f2d7b8e14370c6049cd2be279b488577ccb7dbfba3808'),
        (317524,solver,'wide_add','bc596280708ec8619b686c744a71dcf6a1971c7eb1ebc0e7ad70b72da1283658'),
        (317525,solver,'wide_sphere_add','50aecb670cb15d9c6839dc8c0b5c84a182a64eae21d19cc20339f0476d6d2d0f')]:
        assert digest(job(root,n,rev)/(file+'.tsv'))==expected,n
        if n in (317506,317507,317510):
            assert digest(job(root,317512 if n==317510 else n+9,stopped)/(file+'.tsv'))==expected
        if file in tables:
            with (job(root,n,rev)/(file+'.tsv')).open() as f:
                old = list(DictReader(f,delimiter='\t'))
            assert old==[{k:v for k,v in row.items() if k!='marked'}
                         for row in tables[file] if row['case']!='repeat']
    for n,file in [(317520,'conditional_edits'),(317521,'rigid_rates')]:
        d = job(root,n)
        assert digest(d/'cpp')=='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
        assert digest(d/'sphere')=='c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b'
        assert digest(d/(file+'.tsv'))==hashes[file]
        for row in tables[file]:
            check_case(d,row)
        print(n,'all cuts and serial frames checked')


if __name__=='__main__':
    tables = {name:table(name) for name in hashes}
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),tables)
