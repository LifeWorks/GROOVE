"""Point additions from native and C++ parents and a C++ return."""
import csv
import os
from point_inputs import prepare
import shutil
import subprocess
from site_switch import cpp, rust, root

dynamic = os.getenv("SUITE") == "dynamic_add"
sphere = os.getenv("SPHERE") == "1"
reference = root/"sphere" if sphere else cpp
constraint = os.getenv("CONSTRAINT")
if constraint:
    assert constraint in ("flat","combined","axial","axial_bulk","bulk_axial") and not sphere and not dynamic
resident = os.getenv("RESIDENT_PRODUCTS") == "1"
if resident:
    assert constraint in (None,"axial","axial_bulk","bulk_axial")
copies = 4 if resident and constraint == "axial" else 12
two_batches = sphere or bool(constraint) or resident
seeds = (1,2,3,4,7,11,19,123) if resident and constraint else (1,2,7,123)
cases = ("parent","bound_parent") if dynamic else ("history","release")
orders = ("rate-first","add-first")
if os.getenv("POINT_SEED"):
    selected = int(os.environ["POINT_SEED"])
    assert constraint=="flat" and selected in seeds
    seeds = (selected,)
isolated = bool(os.getenv("POINT_CASE") or os.getenv("POINT_ORDER"))
moderate = os.getenv("PLANE_RATES") == "moderate"
parallel_table = bool(os.getenv("GROOVE_SURV_DIR"))
if os.getenv("PLANE_RATES"):
    assert moderate and (isolated or parallel_table) and constraint=="flat"
if isolated:
    case = os.environ["POINT_CASE"]
    order = os.environ["POINT_ORDER"]
    assert constraint=="flat" and len(seeds)==1 and case in cases and order in orders
    cases,orders = (case,),(order,)


def run(case, seed, order):
    folder = root/f"{case}-{seed}-{order}"
    changes = prepare(folder,case,order,constraint=constraint,sphere=sphere,
                      dynamic=dynamic,two_batches=two_batches)
    distance = None
    if resident:
        # Declare D first. A separate edit activates CD at the same step.
        # This preserves the exact unfiltered draws for both partners.
        original = folder/"d.inp"
        header,rules = original.read_text().split("start reactions")
        original.write_text(header)
        if copies != 12:
            for name in "cd":
                path = folder/(name+".inp")
                text = path.read_text()
                assert text.count(" : 12") == 1
                path.write_text(text.replace(" : 12",f" : {copies}"))
        assert "sigma = 2.0" in rules
        (folder/"resident.inp").write_text("start reactions"+rules)
        changes.insert(changes.index("d.inp")+1,"resident.inp")
    if moderate:
        # Keep the unmodified reference executable. This separate control
        # uses the history input's association rate for the expensive tables.
        for filename in (["model.inp","rates.inp"] if case=="release" else [])+["cd.inp"]:
            path=folder/filename
            old="onRate3Dka = "+("1e6" if filename=="cd.inp" else "1e7")
            text=path.read_text()
            assert text.count(old)==1
            path.write_text(text.replace(old,"onRate3Dka = 988.19"))
    args=[rust,"-f","model.inp","--serial-neighbors"]
    start=["-s",str(seed),"-c","contact.txt"]
    def invoke(name, command, where=folder):
        with (where/(name+".log")).open("w") as log:
            # Building the reference plane integral tables can take minutes.
            timeout=45
            if constraint=="flat" and command[0]==reference:
                timeout=3600 if (isolated or parallel_table) and not moderate else 720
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
            if edit == "resident.inp":
                coords = (folder/f"edit{i-1}"/"final_coords.xyz").read_text().splitlines()[2:]
                points = {k:[tuple(map(float,r.split()[1:])) for r in coords if r.split()[0] == k] for k in "CD"}
                assert all(len(values) == copies*2 for values in points.values())
                distance = min(sum((x-y)**2 for x,y in zip(a,b))**0.5 for a in points["C"] for b in points["D"])
                assert abs(distance-2) > 2e-6
                if distance < 2:
                    # Independent particle positions predate the reaction.
                    # No new positions can be drawn by this edit.
                    for tag,source in (("staged",prior),("native",native),
                                       ("import",["--import-cpp",f"RESTARTS/restart{parent}.dat","--cpp-rng",f"RESTARTS/rng_state{parent}"])):
                        cmd = [*args,*source,"--until",str(parent),"--out",tag]
                        result = subprocess.run(cmd,cwd=folder,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=45)
                        (folder/(tag+".log")).write_bytes(result.stdout)
                        assert result.returncode != 0 and b"overlapping free pair" in result.stdout, (folder,tag,result.stdout)
                    return ["-"]*8 + ["overlap",format(distance,".9f")]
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
            assert a+ar==r+ar==1 and c+cd==d+cd==copies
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
            *compare("from_cpp",parent+1),*compare("back/DATA",split+1)] + (
                ["continued",format(distance,".9f")] if resident else [])


with (root/("dynamic_add.tsv" if dynamic else "point_add.tsv")).open("w") as out:
    writer=csv.writer(out,delimiter="\t",lineterminator="\n")
    writer.writerow("case seed order bonds native in_counts in_xyz in_rng out_counts out_xyz out_rng".replace("bonds", "children" if dynamic else "bonds").split()+
                    (["result","distance"] if resident else []))
    passed=bonded=refused=0
    for case in cases:
        for seed in seeds:
            for order in orders:
                values=run(case,seed,order)
                writer.writerow([case,seed,order,*values])
                print(case,seed,order,*values)
                out.flush()
                if resident and values[8] == "overlap":
                    refused+=1
                    continue
                passed+=all(values[1:8])
                bonded+=values[0]>0
    assert passed and passed+refused==len(cases)*len(seeds)*len(orders), (passed,bonded,refused)
    # For isolated runs the combined archive checks binding coverage.
    if not isolated:
        assert bonded>0
