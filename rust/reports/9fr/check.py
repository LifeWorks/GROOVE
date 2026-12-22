"""Check absolute IDs at each transmission position and the matching transfers."""
import csv
import hashlib
import io
from pathlib import Path
import re
import runpy
import sys

here=Path(__file__).resolve().parent
prior=runpy.run_path(str(here.parent/'9ef/check.py'))
first='38934f907b695309af145d036b7cacf06eb98d53'
fixed='429a0cd34a1214e6ec4f5b2b388a8b67aa73dc16'
brief='job layout switch code reference tx_cpp tx_rust forward_cpp forward_rust trajectories crossed imports table_sha256'.split()
regression={318090:('exterior',317443),318093:('crossing',317440),
            318094:('competition',317442),318095:('concurrent',317441)}
jobs=[(318082,'only'),(318084,'last'),(318086,'first'),
      (318098,'last'),(318100,'middle'),(318102,'first'),(318104,'only'),(318106,'after_switch')]


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def ids(path):
    text=path.read_text().split('#Reactions')[1].split('#All Molecules')[0]
    tx=re.findall(r'^(\d+) 0 *\n7 0 *$',text,re.M)
    fw=re.findall(r'^(\d+) (\d+) nonspecified',text,re.M)
    assert [int(j) for _,j in fw]==list(range(len(fw)))
    return ','.join(tx),','.join(i for i,_ in fw) or '-'


def expected(layout,switch):
    slot={'first':0,'only':0,'middle':4,'last':14,'after_switch':15}[layout]
    count=0 if layout=='only' else 7
    source=list(range(0,2*count,2))
    if switch:
        source.append(2*count)
    return f'{slot},{slot+1}',','.join(str(i+2*int(i>=slot)) for i in source) or '-'


def collect(root,verify):
    yield brief
    for start,layout in jobs:
        for switch in ([1] if start==318106 else [0,1]):
            n=start+switch if start!=318106 else start
            code=fixed if n>=318098 else first
            job=root/f'{n}.bcm11'
            failed=n in (318084,318085)
            ref=prior['diagnostic' if switch else 'standard']
            table=job/('compartment_switch.tsv' if switch else 'compartment_states.tsv')
            rows=read(table)
            if verify:
                log=(job/'job.log').read_text()
                assert log.startswith('Testing '+code+'\n') and log.endswith(f'exit={int(failed)}\n')
                assert prior['digest'](job/'cpp')==ref
                assert prior['digest'](table)==prior['hashes']['switch_before' if failed else 'states']
            for r in rows if verify else rows[:1]:
                folder=job/'-'.join(r[k] for k in ('direction','case','gap','seed'))
                cpp,fw=ids(folder/'RESTARTS/restart3.dat')
                rs,other=ids(folder/'split/restart.dat')
                assert (cpp,fw)==expected(layout,switch)
                assert (rs,other)==expected('first' if failed else layout,switch)
                if verify:
                    if failed:
                        assert 'binary reaction mismatch at record 2' in (folder/'import.log').read_text()
                    else:
                        prior['verify_case'](folder,r,switch)
            yield [n,layout,switch,code,ref,cpp,rs,fw,other,len(rows),sum(r['cross']!='-' for r in rows),
                   sum(int(r['from_cpp']) for r in rows),prior['digest'](table)]


def generate(root,verify):
    buf=io.StringIO()
    csv.writer(buf,delimiter='\t',lineterminator='\n').writerows(collect(root,verify))
    return buf.getvalue()


def check(root):
    data=here/'positions.tsv'
    assert hashlib.sha256(data.read_bytes()).hexdigest()==(here/'positions.sha256').read_text().split()[0]
    rows=read(data)
    assert len(rows)==15 and {int(r['job']) for r in rows}==set(range(318082,318088))|set(range(318098,318107))
    for r in rows:
        n=int(r['job'])
        switch=int(r['switch'])
        failed=n in (318084,318085)
        assert r['code']==(first if n<318098 else fixed)
        assert r['reference']==prior['diagnostic' if switch else 'standard']
        assert (r['tx_cpp'],r['forward_cpp'])==expected(r['layout'],switch)
        assert (r['tx_rust'],r['forward_rust'])==expected('first' if failed else r['layout'],switch)
        assert r['table_sha256']==prior['hashes']['switch_before' if failed else 'states']
        assert r['trajectories']=='32' and r['crossed']=='10' and int(r['imports'])==32*int(not failed)
    if root:
        assert generate(root,True)==data.read_text()
        for n,(name,previous) in regression.items():
            a=prior['job'](root,n,first)
            b=prior['job'](root,previous,prior['reset'])
            assert prior['digest'](a/(name+'.tsv'))==prior['digest'](b/(name+'.tsv'))
        for n,rev,count in [(318088,first,707),(318089,first,610),(318107,fixed,707),(318109,fixed,610)]:
            prior['job'](root,n,rev,count)
    print('9 final layouts, 288 trajectories, 90 transfers, 864 continuations and 64 original import failures')


if __name__=='__main__':
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit('use python3 -B check.py [target/pbs]')
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
