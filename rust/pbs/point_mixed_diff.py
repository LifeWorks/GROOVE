"""Replay the template differences from 353199 and retain each changed line."""
from itertools import zip_longest
from pathlib import Path
from tempfile import TemporaryDirectory
import csv

from point_contact_exchange import RUN, run, incoming
from point_contact_stages import native, options
from point_mixed_stages import records, edit
from point_mixed_exchange import load


def parts(path):
    data = (path/"restart.dat").read_text()
    rows = data.split("#All Molecules and coordinates\n",1)[1].splitlines()
    slots = []
    for i,line in enumerate(rows):
        if line.startswith("#"):
            break
        if i and (i-1)%9==0:
            slots.append(line.split()[:4])
    tables = data.split("#MolTemplates\n",1)[1].split("#All Molecules and coordinates\n",1)[0]
    templates,reactions = tables.split("#Reactions\n")
    return (templates,reactions)," ".join(",".join(p) for p in slots)


def main():
    with Path("rust/reports/9sc/after.tsv").open() as f:
        cases = [r for r in csv.DictReader(f,delimiter="\t") if r["order"]=="0"]
    assert len(cases)==65
    with TemporaryDirectory(dir="/tmp") as tmp, (RUN/"fields.tsv").open("x") as f:
        root = Path(tmp)
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow("stage case origin step delay first_order restored_order section line before after old_slots new_slots".split())
        for label in ("9rq","9rw"):
            folder = root/label
            folder.mkdir()
            load(folder,label)
        for i,r in enumerate(cases):
            case,label = r["case"],r["stage"]
            src = root/label/case
            t = int(r["step"])
            assert r["delay"]=="2"
            edit(src,case.split("-")[1])
            args = incoming(src,t) if r["origin"]=="cpp" else ["-s",case[-1],"-c","initial.txt"]
            before = run(src,root/f"before-{i}",t,args)
            active = run(src,root/f"edit-{i}",t+2,native(before)+options("schedule","change"))
            after = run(src,root/f"restore-{i}",t+2,native(active)+options("schedule","change","reset"))
            assert records(before)==r["first_order"] and records(after)==r["restored_order"]
            prior,old = parts(before)
            final,new = parts(after)
            for section,a,b in zip(("templates","reactions"),prior,final):
                for n,(x,y) in enumerate(zip_longest(a.splitlines(),b.splitlines()),1):
                    if x!=y:
                        out.writerow([label,case,r["origin"],t,2,records(before),records(after),
                                      section,n,repr(x),repr(y),old,new])
    print(len(cases),"exact saved digest pairs")


if __name__=="__main__":
    main()
