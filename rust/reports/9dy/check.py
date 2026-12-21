"""Compare ordinary exchange counts before and after removing the separate scan."""
import csv
import hashlib
from pathlib import Path
import re
import sys

here=Path(__file__).resolve().parent
rev='3248d462cb788c8c3b84458f26c8bde51f46fa5f'
cases=[
    ('population',317345,317357,'d12467a397cb6834ca807b4ca9082510aca4e2f90b95b70cb4e95b971f07afa4',
     '122ab398a7c3262b3b925f7246c4adb40a2950524b3bd3b2210f1a76b6c49995'),
    ('birth',317347,317358,*['baaf1c6337775698a2c0748fcaa2adb5431f8a8c81db90b7a8cea55ab5e5bcfa']*2),
    ('death',317339,317361,*['a6324ba2f9dae98cf8501264b00d19286c560123c44423b433ede4d3346b245f']*2),
]
keys=['rounds','messages','bytes','flags']


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def totals(folder,table):
    def rows(file):
        with file.open() as f:
            yield from csv.DictReader(f,delimiter='\t')
    result=[0]*4
    segments=steps=0
    for r in rows(folder/f'{table}.tsv'):
        segments+=1
        path=folder/r['variant']/r['seed']/r['case']
        for rank in range(int(r['ranks'])):
            data=list(rows(path/f'traffic-{rank}.tsv'))
            assert len(data)==int(r['last'])-int(r['first'])
            for i,record in enumerate(data):
                assert int(record['step'])==int(r['first'])+i+1
                steps+=1
                for j,key in enumerate(keys):
                    result[j]+=int(record[key])
    return [segments,steps,*result]


def collect(root):
    for job,n in [(317355,620),(317356,21),(317357,0),(317358,0),(317359,0),(317360,531),(317361,0)]:
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        if n:
            assert sum(map(int,re.findall(r'^test result: ok\. (\d+) passed',log,re.M)))==n
    assert len((root/'317356.bcm11/space.tsv').read_text().splitlines())==94
    folder=root/'317359.bcm11'
    for n in (1,2,4):
        assert sha(folder/f'metrics-{n}.tsv')=='5744accb6b9fb71961cf7fda7386553df47390058e0093dac17589a890b55141'
    assert sha(folder/'intervals.tsv')=='e9e7f0b3014487f2f38e3f8e8ce811710f3f0b12d54aa60403248dd61c7f2973'
    out=[['case','job','segments','steps',*keys,'table_sha256']]
    for table,old,new,first,second in cases:
        for job,digest in [(old,first),(new,second)]:
            folder=root/f'{job}.bcm11'
            assert sha(folder/f'{table}.tsv')==digest
            out.append([table,job,*totals(folder,table),digest])
    return ''.join('\t'.join(map(str,row))+'\n' for row in out)


def check(raw):
    rows=list(csv.DictReader(raw.splitlines(),delimiter='\t'))
    assert len(rows)==6
    for i,(table,old,new,first,second) in enumerate(cases):
        before,after=rows[2*i:2*i+2]
        for row,job,digest in [(before,old,first),(after,new,second)]:
            assert (row['case'],int(row['job']),row['table_sha256'])==(table,job,digest)
        for key in ['segments','steps','flags']:
            assert before[key]==after[key]
        diff=[int(before[k])-int(after[k]) for k in keys]
        if table=='death':
            assert diff==[0]*4
        else:
            assert diff[0]>0 and diff[1]>0 and diff[2]==16*diff[1]
            if table=='population':
                assert diff[:2]==[9816,11376]
        print(table, 'rounds, messages and bytes saved', *diff[:3])


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    path=here/'traffic.tsv'
    if len(sys.argv)>1:
        raw=collect(Path(sys.argv[1]))
        print(raw,end='')
        if path.exists():
            assert path.read_text()==raw
    else:
        raw=path.read_text()
    check(raw)
