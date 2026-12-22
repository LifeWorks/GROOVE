"""Compare serial operation order on the small-capacity controls against 9eu."""
import csv
from io import StringIO
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
baseline = here.parent/"9eu"
tools = run_path(str(baseline/"measure.py"))
table,digest = tools["table"],tools["digest"]
jobs = {
    "offset":("71a3423d2c5209123b0be45f2ef471a3076fba45",(317779,317777,317778)),
}


def collect(root,rev,experiments):
    out = StringIO()
    w = csv.writer(out,delimiter="\t",lineterminator="\n")
    old = table(baseline/"cuts.tsv")
    w.writerow([*old[0],"final"])
    at = 0
    for name,n in zip(("small","turnover","placement"),experiments):
        run = root/f"{n}.bcm11"
        log = (run/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]=="exit=0"
        assert digest(run/"cpp")=="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
        rows = table(run/"surface_capacity.tsv")
        previous = table(baseline/(name+".tsv"))
        assert len(rows)==len(previous)
        for row,prior in zip(rows,previous):
            assert all(row[k]==prior[k] for k in prior if k!="final")
            d = run/"-".join(list(row.values())[:4])
            for cut in tools["inspect"](d,row):
                assert [name,*map(str,cut[:4])]==list(old[at].values())[:5]
                w.writerow([name,*cut,row["final"]])
                at += 1
        print(n,name,len(rows),at,flush=True)
    assert at==len(old)
    return out.getvalue().encode()


if __name__=="__main__":
    for name,args in jobs.items():
        (Path(sys.argv[2])/(name+".tsv")).write_bytes(collect(Path(sys.argv[1]),*args))
