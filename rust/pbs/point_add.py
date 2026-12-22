"""Point additions from native and C++ parents and a C++ return."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root

fixtures = Path("rust/tests/fixtures")
dynamic = os.getenv("SUITE") == "dynamic_add"
sphere = os.getenv("SPHERE") == "1"
reference = root/"sphere" if sphere else cpp
constraint = os.getenv("CONSTRAINT")
if constraint:
    assert constraint in ("flat","combined","axial","axial_bulk","bulk_axial") and not sphere and not dynamic
two_batches = sphere or bool(constraint)
seeds = (1,2,7,123)
cases = ("parent","bound_parent") if dynamic else ("history","release")
orders = ("rate-first","add-first")
if os.getenv("POINT_SEED"):
    selected = int(os.environ["POINT_SEED"])
    assert constraint=="flat" and selected in seeds
    seeds = (selected,)
isolated = bool(os.getenv("POINT_CASE") or os.getenv("POINT_ORDER"))
if isolated:
    case = os.environ["POINT_CASE"]
    order = os.environ["POINT_ORDER"]
    assert constraint=="flat" and len(seeds)==1 and case in cases and order in orders
    cases,orders = (case,),(order,)


def track_inputs(folder,base):
    # Start with a pair on the central line. A soluble template in
    # the second rule changes the serial TwoD flag after the restart.
    free = {"axial": "", "axial_bulk": "D", "bulk_axial": "C"}[constraint]
    for k in "ARCD":
        if k!=free:
            path=folder/f"{k}.mol"
            text=path.read_text()
            old="D       = [20.0,20.0,20.0]"
            assert old in text
            path.write_text(text.replace(old,"isPromoter = true\nD = [20.0,0.0,0.0]"))
    return base.replace("[32,32,32]","[128,16,8]")


def planar_inputs(folder,base):
    for k in "ARCD":
        if constraint=="flat" or k in "RC":
            path=folder/f"{k}.mol"
            text=path.read_text()
            old="D       = [20.0,20.0,20.0]"
            assert old in text
            path.write_text(text.replace(old,"isLipid = true\nD = [2.0,2.0,0.0]"))
    (folder/"contact.txt").write_text(''.join(
        f'ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{0:8.3f}{-5:8.3f}\n'
        for i,(k,x) in enumerate(zip("AR",(-1,1)))))
    return base.replace("[32,32,32]","[32,32,10]")


def run(case, seed, order):
    folder = root/f"{case}-{seed}-{order}"
    folder.mkdir()
    if dynamic:
        for name in ("A","R","RNA"):
            shutil.copy(Path("sample_inputs/VALIDATE_SUITE/clock_model")/f"{name}.mol",folder)
        shutil.copy(fixtures/f"turnover/{case}.txt",folder/"contact.txt")
        base=(fixtures/f"turnover/{case}.inp").read_text().replace(
            "start parameters","start parameters\n    RNGwrite = 1\n    checkPoint = 1")
        (folder/"rates.inp").write_text("start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\n"
                                        "onRate3Dka = 1e9\noffRatekb = 0\nend reactions\n")
    else:
        for name in ("A.mol","R.mol","contact.txt"):
            shutil.copy(fixtures/"pair"/name,folder)
        base=(fixtures/f"rate_restart/pair-{case}.inp").read_text().replace("939.993","32")
        shutil.copy(fixtures/f"rate_restart/pair-{case}.add",folder/"rates.inp")
    if sphere:
        box = "waterBox = [1612,1612,1612]" if dynamic else "WaterBox = [32,32,32]"
        assert box in base
        base=base.replace(box,f"isSphere = true\n    sphereR = {806 if dynamic else 16}")
    for kind in ("C","D"):
        (folder/f"{kind}.mol").write_text((folder/"R.mol").read_text().replace("Name    = R",f"Name    = {kind}"))
    if constraint in ("flat","combined"):
        base=planar_inputs(folder,base)
    elif constraint:
        base=track_inputs(folder,base)
    (folder/"model.inp").write_text(base)
    source=(fixtures/"rate_restart/pair-release.inp").read_text().split("start reactions")[1]
    extra=source.replace("A(a","C(r").replace("R(r","D(r")
    (folder/"extra.inp").write_text("start molecules\nC : 12\nD : 12\nend molecules\nstart reactions"+extra)
    changes=["rates.inp","extra.inp"]
    if order=="add-first":
        changes.reverse()
    if two_batches:
        (folder/"c.inp").write_text("start molecules\nC : 12\nend molecules\n")
        (folder/"d.inp").write_text("start molecules\nD : 12\nend molecules\nstart reactions"+extra)
        (folder/"cd.inp").write_text("start reactions\nC(r) + D(r) <-> C(r!1).D(r!1)\n"
                                     "onRate3Dka = 1e6\noffRatekb = 0\nend reactions\n")
        idx=changes.index("extra.inp")
        changes[idx:idx+1]=["c.inp","d.inp"]
        changes.append("cd.inp")
    args=[rust,"-f","model.inp","--serial-neighbors"]
    start=["-s",str(seed),"-c","contact.txt"]
    def invoke(name, command, where=folder):
        with (where/(name+".log")).open("w") as log:
            # Building the reference plane integral tables can take minutes.
            timeout=45
            if constraint=="flat" and command[0]==reference:
                timeout=3600 if isolated else 720
            subprocess.run(command,cwd=where,stdout=log,stderr=log,check=True,timeout=timeout)
    invoke("cpp",[reference,"-f","model.inp",*start])
    parent = 3 if dynamic else 1
    split = parent + 2
    invoke("original",[*args,*start,"--until",str(parent),"--out","original"])
    native=["-r","original/restart.rsdat"]
    prior=native
    for i,edit in enumerate(changes):
        args+=["-a",edit]
        if two_batches:
            name=f"edit{i}"
            invoke(name,[*args,*prior,"--until",str(parent),"--out",name])
            prior=["-r",f"{name}/restart.rsdat"]
    invoke("rs",[*args,*native,"--out","rs"])
    invoke("from_cpp",[*args,"--import-cpp",f"RESTARTS/restart{parent}.dat","--cpp-rng",f"RESTARTS/rng_state{parent}","--out","from_cpp"])
    invoke("split",[*args,*native,"--until",str(split),"--export-cpp","--out","split"])
    invoke("resume",[*args,"-r","split/restart.rsdat","--out","resume"])
    if two_batches:
        invoke("staged",[*args,*prior,"--out","staged"])
        assert (folder/"rs/restart.rsdat").read_bytes()==(folder/"staged/restart.rsdat").read_bytes()
    back=folder/"back"
    back.mkdir()
    for name in ("restart.dat","rng_state"):
        shutil.copy(folder/"split"/name,back)
    invoke("return",[reference,"-r","restart.dat","-s",str(seed)],back)
    def counts(d):
        with (folder/d/"copy_numbers_time.dat").open() as f:
            header,*rows=csv.reader(f)
        assert len(header)==7+int(dynamic) and header[-1]=="C(r!1).D(r!1)",header
        data=[tuple(map(int,r[1:])) for r in rows]
        for row in data:
            a,r,*middle,c,d,ar,cd=row
            assert a+ar==r+ar==1 and c+cd==d+cd==12
            if dynamic:
                assert len(middle)==1 and middle[0]>0
        return data
    full=counts("rs")
    after=counts("back/DATA")
    assert len(full)==11-parent and len(after) in (11-split,12-split)
    if dynamic:
        assert full[-1][2]>full[0][2]
    if len(after)==12-split:
        assert after[-2]==after.pop()
    def compare(where,begin):
        def same(name):
            return (folder/"rs"/name).read_bytes()==(folder/where/name).read_bytes()
        rng=folder/("back" if where=="back/DATA" else where)/"RESTARTS"
        return [int((after if where=="back/DATA" else counts(where))==full[begin-parent-1:]),
                int(same("final_coords.xyz")),
                int(all((folder/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]==
                        (rng/f"rng_state{i}").read_bytes()[:4996] for i in range(begin,11)))]
    return [max(r[2 if dynamic else -1] for r in full),int((folder/"rs/restart.rsdat").read_bytes()==
                                        (folder/"resume/restart.rsdat").read_bytes()),
            *compare("from_cpp",parent+1),*compare("back/DATA",split+1)]


with (root/("dynamic_add.tsv" if dynamic else "point_add.tsv")).open("w") as out:
    writer=csv.writer(out,delimiter="\t",lineterminator="\n")
    writer.writerow("case seed order bonds native in_counts in_xyz in_rng out_counts out_xyz out_rng".replace("bonds", "children" if dynamic else "bonds").split())
    passed=bonded=0
    for case in cases:
        for seed in seeds:
            for order in orders:
                values=run(case,seed,order)
                writer.writerow([case,seed,order,*values])
                print(case,seed,order,*values)
                out.flush()
                passed+=all(values[1:])
                bonded+=values[0]>0
    assert passed==len(cases)*len(seeds)*len(orders), (passed,bonded)
    # For isolated runs the combined archive checks binding coverage.
    if not isolated:
        assert bonded>0
