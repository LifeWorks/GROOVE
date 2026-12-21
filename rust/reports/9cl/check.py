"""Apply the protocol frozen before running the ensembles."""
import csv
import statistics as stats
import sys
from pathlib import Path

path=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name("metrics.tsv")
with path.open() as f:
    rows=[list(map(float,r)) for r in csv.reader(f,delimiter="\t")]
assert [r[0] for r in rows]==list(range(1,4097))
assert all(len(r)==11 for r in rows)
def columns(start):
    cols=list(zip(*(r[start:start+5] for r in rows)))
    cols[2]=[v/10 for v in cols[2]]
    return cols

left,right=columns(1),columns(6)
names=["msd","step1","occupancy","associations","step10","serial_theory","domain_theory"]
margins=[.08,.06,.06,.12,.06,.08,.08]
tests=list(zip(left,right))+[([1.]*4096,left[0]),([1.]*4096,right[0])]
print("metric\tcontrol\ttest\tdelta\tlower\tupper\tmargin\tpass")
passed=True
for name,(a,b),margin in zip(names,tests,margins):
    diff=[y-x for x,y in zip(a,b)]
    mean=stats.mean(diff)
    width=2.70*stats.stdev(diff)/64
    accept=abs(mean)+width<margin
    passed &= accept
    print(name,*(f"{x:.9f}" for x in [stats.mean(a),stats.mean(b),mean,mean-width,mean+width,margin]),int(accept),sep="\t")
if not passed:
    raise SystemExit("equivalence not established")
