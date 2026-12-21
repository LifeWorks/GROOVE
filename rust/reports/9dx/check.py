"""Recompute the paired intervals and compare both MPI experiments."""
import csv
import hashlib
from pathlib import Path
import sys
from compare import compare

here=Path(__file__).resolve().parent
rev='a09ee0567b0c3cb330b5823f757330dc93313ad6'
data='5744accb6b9fb71961cf7fda7386553df47390058e0093dac17589a890b55141'
intervals='e9e7f0b3014487f2f38e3f8e8ce811710f3f0b12d54aa60403248dd61c7f2973'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check():
    assert sha(here/'protocol.md')=='835b2df7f18ec88b14349ff83ee31527a901139ecdc957dc409c9b9be665e520'
    assert sha(here/'metrics.tsv')==data
    assert sha(here/'intervals.tsv')==intervals
    table,passed=compare(here/'metrics.tsv')
    assert passed and table==(here/'intervals.tsv').read_text()
    with (here/'intervals.tsv').open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==32 and all(float(r['lower'])<=0<=float(r['upper']) for r in rows)
    print('24576 paired trajectories, all 32 prespecified comparisons passed')


def verify(root):
    for job,experiment,measurements,stats in [
        (317348,'9dx domain_turnover',data,intervals),
        (317349,'9dt domain_contact',
         '0fdfaca78d4c18e7621b12e320f28373cdc32a465e4c93a00befa0990ade7935',
         '463d3c24e6935ee8fa38924f6b021df42026ef14df4a4b7a1e704733801b1e42')]:
        folder=root/f'{job}.bcm11'
        log=(folder/'job.log').read_text()
        assert log.startswith('Testing '+rev+'\n') and log.endswith('exit=0\n')
        assert 'Experiment '+experiment+'\n' in log
        for n in (1,2,4):
            assert sha(folder/f'metrics-{n}.tsv')==measurements
        assert sha(folder/'intervals.tsv')==stats
    print('All three layouts agree in both experiments, 9dt reproduced exactly')


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
