"""Inspect all orderings and the first divergences before three rigid fixes."""
from csv import DictReader, reader
from hashlib import sha256
from itertools import product
from math import dist, isclose
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
first = "7ef8b2ebf4a1737ba8eb37766e025ffac2661de2"
eligibility = "25736ae06b01f06c2fbe96914653cb73cd8f030b"
probe = "04100b2d591d4eedabc602c2929c0d30966c9197"
wall = "5fe10abf62d9ee8070cbee9c8d2a8f5b757be7fd"
solver = "1bdcbc7c7fadabda0d0f1c6e7240c03bac8c39f4"
hashes = {
    'before': 'bc06483068960c27b39ce54e58a5ac67ac665616c2d77d7f17f9637d11b2279a',
    'wall': '110ab698fc494fb82a087b84072993a2426fb024411fb6b98449022c273836d7',
    'sequence': '0111569014d63c6fcf4ae3d2642d5f4d757796515c811dfea56214f0af9c3201',
}
widths = dict(two=11,mixed=18,state=17)


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def table(stage):
    file = here/(stage+".tsv")
    assert digest(file)==hashes[stage]
    with file.open() as f:
        rows = list(DictReader(f,delimiter="\t"))
    grid = set(product(["box","sphere"],widths,["1","12"],["123","17"],["keep","reopen"]))
    data = {}
    for r in rows:
        key = tuple(r[k] for k in ("boundary","sites","copies","seed","mode"))
        grid.remove(key)
        boundary,case,n,seed,mode = key
        bad_box = boundary=="box" and n=="12" and seed=="17" and stage=="before"
        bad_sphere = boundary=="sphere" and n=="12" and seed=="123" and mode=="keep" and stage!="sequence"
        assert r['immediate']==('counts-3' if bad_box else 'counts-9' if bad_sphere else 'ok')
        assert r['later']=='ok' and r['native']=='6' and r['imports']=='7'
        assert r['versions']=="39,39,39,39,39"
        for prefix,steps in [('direct',10),('late',8)]:
            assert len(r[prefix])==steps and set(r[prefix])<=set(".CDE")
            assert re.fullmatch('[0-9a-f]{64}',r[prefix+'_sha'])
        assert all(0<=int(r[k])<=int(n) for k in ('switches','late_switches'))
        data[key]=r
    assert not grid
    print(stage,sum(r['immediate']=='ok' for r in rows),'/ 48 immediate and 48 / 48 delayed returns')
    return data


def job(root,n,rev=solver,total=None,status=0):
    d = root/f"{n}.bcm11"
    log = (d/"job.log").read_text()
    assert log.startswith("Testing "+rev+"\n") and log.endswith(f"exit={status}\n"),n
    if total:
        assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==total,n
    return d


def frames(path,width):
    lines = (path/'trajectory.xyz').read_bytes().splitlines()
    assert len(lines)%width==0
    poses = {}
    for i in range(0,len(lines),width):
        assert int(lines[i])==width-2
        step = int(lines[i+1].split()[-1])
        current = lines[i+2:i+width]
        assert step not in poses or (step==10 and poses[step]==current)
        poses[step] = current
    return poses


def counts(path):
    with (path/"copy_numbers_time.dat").open() as f:
        labels,*rows = reader(f)
    return labels, [list(map(int,r[1:])) for r in rows]


def rng(path,i):
    raw = (path/f'RESTARTS/rng_state{i}').read_bytes()
    assert len(raw)>=4996
    return raw[:4996]


def compare(d,case):
    width = widths[case['sites']]+13*int(case['copies'])
    for label,first in [('direct',1),('late',3)]:
        start = d/label
        header,values = counts(start)
        poses = frames(start,width)
        assert len(values)==11-first and sorted(poses)==list(range(first,11))
        assert ''.join(next((k for k,count in zip('CDE',[r[-4],r[-2],r[-1]]) if count),'.') for r in values)==case[label]
        assert values[-1][header.index('E(x~P)')-1]==int(case['switches' if first==1 else 'late_switches'])
        for target in [label]+([f'n{i}' for i in range(1,6)] if first==1 else ['resume']):
            assert digest(d/target/'restart.rsdat')==case[label+'_sha']
        labels = ['foreign',*[f's{i}' for i in range(1,6)],'immediate'] if first==1 else ['late_in','later']
        for name in labels:
            cpp = name in ('immediate','later')
            output = d/name/'DATA' if cpp else d/name
            step = 6 if name=='later' else first
            h,actual = counts(output)
            assert h==header and actual==values[step-first:]+([values[-1]] if cpp else [])
            assert frames(output,width)=={i:poses[i] for i in range(step+cpp,11)}
            assert digest(output/'final_coords.xyz')==digest(start/'final_coords.xyz')
            assert all(rng(start,i)==rng(d/name,i) for i in range(step+1,11))
            if not cpp:
                assert digest(output/'transition_matrix_time.dat')==digest(start/'transition_matrix_time.dat')
    for n in range(1,6):
        prefix = d/f'p{n}'
        native = (prefix/'restart.rsdat').read_text().splitlines()
        assert native[0].split()[1]=='39' and native[1].split()[1]=='1'
        assert int(native[1].split()[2])==3+int(case['copies'])*((n>=2)+(n>=4))
        assert ' BR1 '+native[1].split()[0]+' ' in (prefix/'restart.dat').read_text()


def verify(root,tables):
    for n,rev,total in [(317529,first,648),(317532,eligibility,649),(317542,wall,650),(317550,solver,651)]:
        job(root,n,rev,total)
        job(root,n+1,rev,total-89)
    for n,rev,stage in [(317540,probe,"before"),(317541,wall,"wall"),(317549,solver,"sequence")]:
        d = job(root,n,rev,status=int(n!=317549))
        assert digest(d/'rigid_sequence.tsv')==hashes[stage]
        assert digest(d/'cpp')=='cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4'
        assert digest(d/'sphere')=='c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b'
        if n==317549:
            for key,r in tables['sequence'].items():
                compare(d/'-'.join(key),r)
    for n,rev,file,want in [
        (317534,eligibility,'conditional_edits','f690389d946531cb5785f9cda57145f7a2d100071844bc6ddc6e50e429e57b79'),
        (317535,eligibility,'rigid_rates','d075eb287fec40b5cc0b71af2c05bc9c864311cdcdfbcbc32ccba12180adda02'),
        (317536,eligibility,'conditional_join','ad975cac5348a47a23496295a1476259c20420d0c37106a84d3706a27f15e69e'),
        (317537,eligibility,'join_history','3e1ce020f632a892ecab0858e6a32aa376115c2fd38fe893a68866eec27a8823'),
        (317538,eligibility,'state_competition','6253f03369bc290b3744f22ce3b4149b92d0a23cbbbb054cb2f4ad51682fc67b'),
        (317544,wall,'wide_add','bc596280708ec8619b686c744a71dcf6a1971c7eb1ebc0e7ad70b72da1283658'),
        (317545,wall,'wide_sphere_add','50aecb670cb15d9c6839dc8c0b5c84a182a64eae21d19cc20339f0476d6d2d0f')]:
        assert digest(job(root,n,rev)/(file+'.tsv'))==want
        again = {317534:317554,317535:317555,317538:317556,317544:317552,317545:317553}.get(n)
        if again:
            assert digest(job(root,again)/(file+'.tsv'))==want
    for n,rev,folder,step in [
        (317528,first,'box-two-12-123-keep',6),
        (317531,eligibility,'box-two-12-17-keep',3),
        (317541,wall,'sphere-two-12-123-keep',9)]:
        d = job(root,n,rev,status=1)/folder
        old = d/'direct'
        cpp = d/'immediate'
        original = frames(old,167)
        control = frames(cpp/'DATA',167)
        assert all(original[i]==control[i] and rng(old,i)==rng(cpp,i) for i in range(2,step))
        assert original[step]!=control[step] and rng(old,step)!=rng(cpp,step)
        current = job(root,317549)/folder/'direct'
        assert frames(current,167)[step]==control[step] and rng(current,step)==rng(cpp,step)
        if step==6:
            assert counts(old)[1][4][-5:]==[1,0,0,1,0]
            assert counts(old)[1][5][-5:]==[1,0,0,0,0]
            assert counts(current)[1][5][-5:]==[1,0,1,0,0]
        if step==3:
            assert control[step][1].split()==[b'A',b'-2.205024',b'22.175042',b'3.086312']
        if step==9:
            xyz = lambda line: list(map(float,line.split()[1:]))
            # Slot 4 is the second four-site D. Its b2 site is row 16.
            separation = dist(xyz(original[9][2]),xyz(original[8][16]))
            assert isclose(separation,0.698791,abs_tol=1e-6),separation
            for directory in [current,cpp]:
                for i,events in [(8,0),(9,2),(10,2)]:
                    text = (directory/f"RESTARTS/restart{i}.dat").read_text()
                    assert int(text.split('#counterArrays.NLoops .nCancels')[1].split()[2])==events
    print("Verified the three first divergences, native states, transition tables, all poses and MT suffixes")


if __name__=='__main__':
    tables = {name:table(name) for name in hashes}
    final = tables['sequence']
    for key,r in final.items():
        for old in ['before','wall']:
            prior = tables[old][key]
            assert prior['late_sha']==r['late_sha']
            assert (prior['direct_sha']==r['direct_sha'])==(prior['immediate']=='ok')
    print(sum(int(r['switches']) for r in final.values()),'immediate E activations,',
          sum(int(r['late_switches']) for r in final.values()),'delayed E activations')
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),tables)
