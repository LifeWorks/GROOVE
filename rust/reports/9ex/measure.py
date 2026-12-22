"""Independent raw measurements for the single-rule capacity tests."""
import csv
from io import StringIO
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
base = run_path(str(here.parent/"9eu/measure.py"))
digest,table = base["digest"],base["table"]
revision = "caae79712504da2a1eff1d00d66f20e11342fb6a"
jobs = {"small":317808,"turnover":317809,"placement":317811}


def measure(root,experiments=jobs,rev=revision):
    out = StringIO()
    writer = csv.writer(out,delimiter="\t",lineterminator="\n")
    writer.writerow(table(here.parent/"9eu/cuts.tsv")[0].keys())
    for name,n in experiments.items():
        d = root/f"{n}.bcm11"
        log = (d/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]=="exit=0"
        assert digest(d/"cpp")=="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
        rows = table(d/"surface_capacity.tsv")
        assert [tuple(list(r.values())[:4]) for r in rows]==base["cases"](name)
        for row in rows:
            path = d/"-".join(list(row.values())[:4])
            for cut in base["inspect"](path,row,single=True):
                writer.writerow([name,*cut])
        print(name,n,len(rows),"verified histories",flush=True)
    return out.getvalue().encode()


if __name__=="__main__":
    (Path(sys.argv[2])/"cuts.tsv").write_bytes(measure(Path(sys.argv[1])))
