"""Make a clustered free-point input and check output and message profiles."""
import csv
import shutil
import sys
from pathlib import Path

root=Path(sys.argv[1])
if sys.argv[2]=="prepare":
    source=Path("rust/tests/fixtures/pair")
    shutil.copy(source/"A.mol", root/"A.mol")
    model=(source/"distributed.inp").read_text().split("start reactions")[0]
    model=model.replace("A : 1","A : 512").replace("    R : 2\n","").replace("40,40,40","800,800,800").replace("nItr = 33","nItr = 9")
    (root/"cluster.inp").write_text(model+"start reactions\nend reactions\n")
    with (root/"cluster.txt").open("w") as f:
        for i in range(512):
            x=-360+16*(i%8)
            y=-80+16*(i//8%8)
            z=-80+16*(i//64)
            f.write(f"ATOM  {i+1:5} COM    A  {i+1:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    sys.exit()

def table(name):
    with name.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

with (root/"traffic.tsv").open("w") as f:
    out=csv.writer(f,delimiter="\t",lineterminator="\n")
    out.writerow("case rank steps rounds messages bytes flags communication_ns step_ns load_before load_after partition_ns".split())
    for label,n,steps in (("full",2,32),("first",2,3),("same",2,29),("up",4,29),("down",1,29),("hybrid",2,29),("fixed",4,8),("balanced",4,8)):
        loaded=[]
        for rank in range(n):
            data=table(root/label/f"traffic-{rank}.tsv")
            assert len(data)==steps
            loaded.append(data)
            def total(key):
                return sum(int(r[key]) for r in data)
            assert all(int(r["communication_ns"])<=int(r["step_ns"]) for r in data)
            free=label in ("fixed","balanced")
            assert all(int(r["rounds"])== (2 if free else 4+2*int(r["flags"])) for r in data)
            assert free or all(int(r["flags"])>=1 for r in data)
            assert total("messages") <= total("rounds")*(n-1)
            keys="rounds messages bytes flags communication_ns step_ns".split()
            sample=data[3] if free else data[-1]
            out.writerow([label,rank,steps,*map(total,keys),sample["before"],sample["after"],total("partition_ns")])
        if label=="balanced":
            before=[int(d[3]["before"]) for d in loaded]
            after=[int(d[3]["after"]) for d in loaded]
            print("repartition",before,after)
            assert sum(before)==sum(after)==512 and max(after)<max(before)*0.5
        if label=="first":
            assert sum(int(table(root/label/f"events-{r}.tsv")[-1]["migrated_dimers"]) for r in range(n))==1
        if label in ("same","up","down","hybrid"):
            assert table(root/f"{label}.tsv")==table(root/"full.tsv")[9:]
print("four continuations, migration boundary, balanced and fixed outputs agree")
