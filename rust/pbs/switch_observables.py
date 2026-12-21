"""Independent state labels, including repeated returns to the first state."""
import csv
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root, exchange

fixture = Path("rust/tests/fixtures/site_switch")


def run(shape, case, seed, rate):
    folder = root / f"{shape}-{case}-{seed}-{rate}"
    folder.mkdir()
    point = shape == "point"
    template = fixture.parent/"point_types/A.mol" if point else fixture/"A.mol"
    shutil.copy(template, folder)
    x,y = "LH" if point else "UP"
    model = (fixture/"order.inp").read_text().split("start reactions")[0] + "start reactions\n"
    # One particle lets us reconstruct each direction independently from
    # the population output, including multiple visits to the same state.
    labels = {"single":("up",None), "shared":("up","up"), "distinct":("up","down"),
              "return":(None,"down")}[case]
    for start,end,label in ((x,y,labels[0]),(y,x,labels[1])):
        model += f"    A(x~{start}) -> A(x~{end})\n    rate = {rate}\n"
        if label:
            model += f"    observeLabel = {label}\n"
    (folder/"model.inp").write_text(model+"end reactions\n")
    args = ["-f","model.inp","-s",str(seed)]
    for name,cmd in (("cpp",[cpp,*args]),("rust",[rust,*args,"--out","rs"])):
        with (folder/(name+".log")).open("w") as log:
            subprocess.run(cmd,cwd=folder,check=True,stdout=log,stderr=log,timeout=45)
    split = exchange(folder,seed)
    def read(where):
        file = folder/where/"observables_time.dat"
        if not file.exists():
            return []
        with file.open() as f:
            return list(csv.reader(f))
    wanted = {}
    for i,name in enumerate(labels):
        if name:
            wanted.setdefault(name,i)
    header = ["Time (s)", *sorted(wanted)]
    with (folder/"rs/copy_numbers_time.dat").open() as f:
        _, *counts = csv.reader(f)
    assert len(counts)==11 and counts[0][1:3]==["1","0"]
    rows = [header]
    prev,events = 0,0
    for step,r in enumerate(counts):
        state = int(r[2])
        if state!=prev:
            name=labels[prev]
            if name:
                wanted[name]+=1
            prev=state
            events+=1
        if step or len(wanted)==1:
            rows.append([r[0],*(str(wanted[k]) for k in sorted(wanted))] if step else ["0","0"])
    assert rows==read("rs")
    def same(path, step):
        actual=read(path)
        expected = rows if step==0 else [header,*rows[step+int(len(wanted)==1):]]
        if path=="back/DATA":
            expected=expected[2:]
        return int(actual==expected or actual==expected+[expected[-1]])
    return [events,*split,same("DATA",0),same("native",3),same("import",3),same("back/DATA",3)]


with (root/"switch_observables.tsv").open("w") as f:
    w=csv.writer(f,delimiter="\t",lineterminator="\n")
    w.writerow("shape labels seed rate events native from_cpp to_cpp fresh_obs native_obs import_obs return_obs".split())
    passed=0
    for item in product(("point","rigid"),("single","shared","distinct","return"),(1,123),("1e10","4e6")):
        row=run(*item)
        w.writerow([*item,*row])
        f.flush()
        print(*item,*row)
        passed+=all(v==1 for v in row[1:])
    assert passed==32,passed
