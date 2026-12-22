"""Compare reordered creation and removal with template-order controls."""
import csv
from io import StringIO
import os
from pathlib import Path
import runpy
import sys
from types import SimpleNamespace

here = Path(__file__).resolve().parent
reports = here.parent
b = SimpleNamespace(**runpy.run_path(str(reports/"9fz/measure.py")))
rev = "42fe1229f48ac6ee087cdf1681eae1e8cd7168a0"
jobs = {318555:318392,318556:318427,318557:318435,
        318558:318423,318559:318430,318560:318437}


def table(root):
    stream = StringIO()
    w = csv.writer(stream,delimiter="\t",lineterminator="\n")
    for n,ref in jobs.items():
        parent = b.job(root,n,rev)
        original = b.job(root,ref)
        assert b.sha(parent/"body.tsv")==b.sha(original/"body.tsv")
        for row in b.read(parent/"body.tsv"):
            tag = "-".join(row[k] for k in b.identity)
            current = parent/tag
            previous = original/tag
            mode = "reverse" if n<=318557 else "rotate"
            expressions = []
            for raw in (previous/"model.inp").read_text().splitlines():
                a,arrow,z = "".join(raw.partition("#")[0].split()).partition("->")
                if arrow and "0" in (a,z):
                    body = a if z=="0" else z
                    name, items = body[:-1].split("(")
                    sites = items.split(",")
                    if mode=="reverse":
                        sites = sites[::-1]
                        empty = "0"
                    else:
                        sites = sites[1:]+sites[:1]
                        empty = "NuLl" if a=="0" else "NULL"
                    value = name+"("+",".join(sites)+")"
                    expressions.append(empty+"->"+value if a=="0" else value+"->"+empty)
            actual = ["".join(s.split()) for s in (current/"model.inp").read_text().splitlines()]
            assert len(expressions)==(1 if row["model"]=="birth" else 2)
            assert all(actual.count(expr)==1 for expr in expressions)
            for name in ("split/restart.dat","split/rng_state"):
                assert b.sha(current/name)==b.sha(previous/name)
            values = b.sample(current,row)
            if not stream.tell():
                w.writerow(["job","original","pattern",*row,"initial","final","births","losses",
                            "physical_sha256","restart_sha256","serial_sha256"])
            w.writerow([n,ref,mode,*row.values(),*values,b.sha(current/"split/restart.dat")])
    return stream.getvalue()


def inventory(root):
    files_at = runpy.run_path(str(reports/"9ga/measure.py"))["files_at"]
    text = StringIO()
    writer = csv.writer(text,delimiter="\t",lineterminator="\n")
    writer.writerow("job suite revision files cases manifest_sha256 results_sha256".split())
    cwd = Path.cwd()
    try:
        os.chdir(root.parent.parent)
        for n,name in [(318561,"suite"),(318562,"secondary")]:
            job = root/f"{n}.bcm11"
            log = (job/"job.log").read_text().splitlines()
            assert "Testing "+rev in log and log[-1]=="exit=0"
            manifest = job/"manifest.sha256"
            result = job/"results.tsv"
            assert b.read(result)==b.read(reports/"9cr"/(name+".tsv"))
            writer.writerow([n,name,rev,files_at(rev,manifest),len(b.read(result)),b.sha(manifest),b.sha(result)])
    finally:
        os.chdir(cwd)
    return text.getvalue()


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    root, out = [Path(s).resolve() for s in sys.argv[1:]]
    (out/"counts.tsv").write_text(table(root))
    (out/"inventory.tsv").write_text(inventory(root))
