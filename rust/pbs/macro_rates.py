"""Change rates from a native or C++ parent. Return at step three."""
import csv
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root

fixtures=Path("rust/tests/fixtures")

def run(kind,case,seed,order):
    d=root/f"{kind}-{case}-{seed}-{order}"
    d.mkdir()
    for filename in ["A.mol","contact.txt"]+([] if kind=="symmetric" else ["R.mol"]):
        shutil.copy(fixtures/kind/filename,d)
    prefix=fixtures/"rate_restart"/f"{kind}-{case}"
    shutil.copy(prefix.with_suffix(".inp"),d/"model.inp")
    shutil.copy(prefix.with_suffix(".add"),d/"intrinsic")
    expr=(d/"intrinsic").read_text().splitlines()[1]
    on=150 if kind=="symmetric" else 300
    (d/"macro").write_text(f"start reactions\n{expr}\n    onRate3DMacro = {on}\n    offRateMacro = 1e6\nend reactions\n")
    def invoke(label,cmd,where=d):
        with (where/(label+".log")).open("w") as log:
            subprocess.run(cmd,cwd=where,stdout=log,stderr=log,check=True,timeout=45)
    args=["-f","model.inp","-s",str(seed),"-c","contact.txt"]
    invoke("parent",[cpp,*args])
    invoke("native",[rust,*args,"--serial-neighbors","--until","1","--out","native"])
    opts=[rust,"-f","model.inp","--serial-neighbors"]
    for rate in order.split("-"):
        opts.extend(["-a",rate])
    start=["-r","native/restart.rsdat"]
    invoke("full",[*opts,*start,"--out","full"])
    invoke("import",[*opts,"--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1","--out","import"])
    invoke("split",[*opts,*start,"--until","3","--export-cpp","--out","split"])
    invoke("resume",[*opts,"-r","split/restart.rsdat","--out","resume"])
    back=d/"back"
    back.mkdir()
    for f in ("restart.dat","rng_state"):
        shutil.copy(d/"split"/f,back)
    invoke("return",[cpp,"-r","restart.dat","-s",str(seed)],back)
    def counts(path):
        with (path/"copy_numbers_time.dat").open() as f:
            return [r[1:] for r in list(csv.reader(f))[1:]]
    before=counts(d/"full")
    assert len(before)==10
    def same(path,rng,start):
        rows=counts(path)
        wanted=before[start-1:]
        return int((rows==wanted or rows==wanted+[wanted[-1]]) and
            (path/"final_coords.xyz").read_bytes()==(d/"full/final_coords.xyz").read_bytes() and
            all((rng/f"rng_state{i}").read_bytes()[:4996]==(d/f"full/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(start+1,11)))
    return ["".join(row[-1] for row in before),int((d/"full/restart.rsdat").read_bytes()==(d/"resume/restart.rsdat").read_bytes()),
            same(d/"import",d/"import/RESTARTS",1),same(back/"DATA",back/"RESTARTS",3)]

with (root/"macro_rates.tsv").open("w") as file:
    w=csv.writer(file,delimiter="\t",lineterminator="\n")
    w.writerow("kind case seed order bonds native imported returned".split())
    passed=0
    for key in product(("pair","symmetric"),("history","release"),(1,2,7,123),("macro","intrinsic-macro","macro-intrinsic")):
        values=run(*key)
        print(*key,*values)
        w.writerow([*key,*values])
        file.flush()
        passed+=all(values[1:])
    assert passed==48,passed
