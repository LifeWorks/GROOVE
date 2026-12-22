"""Validate the input order, physical files and labels for two independent sources."""
from pathlib import Path
import csv
import io
import runpy
import sys
from types import SimpleNamespace

here=Path(__file__).resolve().parent
b=SimpleNamespace(**runpy.run_path(str(here.parent/'9fz/measure.py')))
rev='2b0b5d5ef733eccdeaffb47f8db7a4fe40658383'
grid={'reverse':(318521,318524,318528),'middle':(318522,318526,318529),'after':(318523,318527,318530)}
cuts={'distinct':3,'shared':1,'plain':5}


def order(path):
    text=(path/'model.inp').read_text().split('start reactions')[1]
    lines=[line.split('#')[0].strip() for line in text.splitlines()]
    sources=[i for i,line in enumerate(lines) if ''.join(line.split()).startswith('0->')]
    pairs=[i for i,line in enumerate(lines) if '<->' in line]
    first,second=sources
    assert len(pairs)==12
    args=[lines[i].split('->')[-1].split('(')[0].strip() for i in sources]
    assert len(set(args))==2
    if second<min(pairs):
        assert args==['pol','gag']
        return 'reverse'
    assert args==['gag','pol'] and second>max(pairs)
    if first<min(pairs):
        return 'middle'
    assert first>max(pairs)
    return 'after'


def table(root):
    out=io.StringIO()
    w=csv.writer(out,delimiter='\t',lineterminator='\n')
    w.writerow('job order case seed style cut initial final births first second physical_sha256 restart_sha256'.split())
    for kind,numbers in grid.items():
        for n,style in zip(numbers,cuts):
            parent=b.job(root,n,rev)
            for row in b.read(parent/'body.tsv'):
                assert row['model']=='dual' and row['style']==style and int(row['cut'])==cuts[style]
                path=parent/'-'.join(row[k] for k in b.identity)
                assert order(path)==kind
                initial,final,births,losses,physics,split=b.sample(path,row)
                assert losses==0 and final==initial+births
                raw=b.csv_rows(path/'rs/copy_numbers_time.dat')
                a,bodies=int(raw[-1][6]),int(raw[-1][11])
                assert final==a+bodies
                w.writerow([n,kind,row['case'],row['seed'],style,cuts[style],initial,final,births,a,bodies,physics,split])
            print(n,kind,style,'verified',flush=True)
    return out.getvalue()


if __name__=='__main__':
    assert __debug__ and len(sys.argv)==3
    (Path(sys.argv[2])/'counts.tsv').write_text(table(Path(sys.argv[1])))
