"""Interleave two new rigid types with three edits across a competing join."""
import csv
from hashlib import sha256
from itertools import product
import os
import shutil
import subprocess
from conditional_join import prepare, widths, extra, templates
from site_switch import cpp, rust, root

labels_mode = os.getenv("RIGID_LABELS","")
assert labels_mode in ("","distinct","shared","overlap")


def inputs(d, boundary, case, copies, mode, labels_mode=labels_mode):
    prepare(d,boundary,case,None)
    p = d/"model.inp"
    model = p.read_text()
    if copies>1:
        p.write_text(model.replace("118.41","45.0").replace("sphereR = 100","sphereR = 25"))
    formulas = [s.strip() for s in model.splitlines() if "<->" in s]
    geom = model.split("    offRatekb = 0\n",1)[1].split("    loopCoopFactor",1)[0]
    def rate(name,expr,on,off):
        (d/name).write_text(f"start reactions\n    {expr}\n    onRate3Dka = {on}\n    offRatekb = {off}\nend reactions\n")
    rate("ac",formulas[1],"1e4" if mode=="keep" else "0","0")
    rate("last",formulas[2] if mode=="keep" else formulas[1],"0" if mode=="keep" else "1","0")
    for kind,count in [("D",4),("E",7)]:
        mol = (templates/"B.mol").read_text().replace("Name = B",f"Name = {kind}")
        mol = mol.replace("# bonds","\n".join(extra[:count-2])+"\n# bonds")
        (d/(kind+".mol")).write_text(mol+"\nstate = x~U~P\nstate = y~U~P\n")
        expr = f"A(a2) + {kind}(b2,x~P,y~P) <-> A(a2!1).{kind}(b2!1,x~P,y~P)"
        on,change = ("100","1e10") if kind=="D" else ("1e7","1e6")
        clause = f"    {expr}\n    onRate3Dka = {on}\n    offRatekb = 0\n{geom}    loopCoopFactor = 1.0\n"
        if labels_mode=="overlap":
            clause += "    observeLabel = activity\n"
        clause += f"    {kind}(x~U) -> {kind}(x~P)\n    rate = {change}\n"
        if labels_mode:
            label=kind if labels_mode=="distinct" else "activity"
            clause += f"    observeLabel = {label}\n"
        (d/kind).write_text(f"start molecules\n    {kind} : {copies}(x~U,y~P)\nend molecules\nstart reactions\n{clause}end reactions\n")
        if kind=="D":
            rate("ad",expr,"1e7","1e8")


def counts(folder, copies, start):
    with (folder/"copy_numbers_time.dat").open() as f:
        header,*rows = csv.reader(f)
    assert len(rows)==11-start
    edges = []
    activation = []
    for i,line in enumerate(rows):
        vals = list(map(int,line[1:]))
        v = dict(zip(header[1:],vals))
        ab,ac,cb,ad,ae = vals[-5:]
        assert v["A(a2)"]+ac+ad+ae==v["C(c1)"]+ac==v["A(a1)"]+ab==1
        assert v["B(b1)"]+cb==v["B(b2)"]+ab==v["C(c2)"]+cb==1
        for kind,n in [("D",ad),("E",ae)]:
            assert v[kind+"(b2)"]+n==copies
            assert v[kind+"(x~P)"]+v[kind+"(x~U)"]==v[kind+"(y~P)"]==copies
            assert v[kind+"(x~P)"]>=n
        assert v["D(x~P)"]==copies*int(start>1 or i>0)
        activation.append(v["E(x~P)"])
        edges.append(next((k for k,n in zip("CDE",[ac,ad,ae]) if n),"."))
    assert activation[0]==0 and activation==sorted(activation)
    return "".join(edges),activation[-1]


def suffix(want,actual,width,first,cpp_resume=False):
    out = actual/"DATA" if cpp_resume else actual
    def observations(path):
        with (path/"copy_numbers_time.dat").open() as f:
            labels,*data = csv.reader(f)
        frames = (path/"trajectory.xyz").read_bytes().splitlines()
        assert len(frames)%width==0
        return labels, [line[1:] for line in data], [frames[i+2:i+width] for i in range(0,len(frames),width)]
    labels,rows,frames = observations(want)
    h,values,xyz = observations(out)
    length = 11-first
    if cpp_resume:
        assert values[-2:]==[values[-1]]*2 and xyz[-2:]==[xyz[-1]]*2
        values.pop()
        xyz.pop()
    assert labels==h and rows[-length:]==values and frames[-length+int(cpp_resume):]==xyz,actual
    assert (want/"final_coords.xyz").read_bytes()==(out/"final_coords.xyz").read_bytes(),actual
    for i in range(first+1,11):
        name = f"RESTARTS/rng_state{i}"
        assert (want/name).read_bytes()[:4996]==(actual/name).read_bytes()[:4996],actual
    if not cpp_resume and len(rows)==length:
        assert (want/"transition_matrix_time.dat").read_bytes()==(out/"transition_matrix_time.dat").read_bytes(),actual
    if labels_mode:
        def read(path):
            with (path/"observables_time.dat").open() as f:
                return list(csv.reader(f))
        obs=read(want)
        assert obs[0]==(["Time (s)","D","E"] if labels_mode=="distinct" else ["Time (s)","activity"])
        assert len(obs)==len(rows)+1
        for row,sample in zip(rows,obs[1:]):
            state=dict(zip(labels[1:],map(int,row)))
            values=[state[f"{name}(x~P)"] for name in "DE"]
            bonds=sum(map(int,row[-2:])) if labels_mode=="overlap" else 0
            expected=values if labels_mode=="distinct" else [sum(values)+bonds]
            assert list(map(int,sample[1:]))==expected,(want,expected,sample)
        other=read(out)
        if cpp_resume:
            expected=obs[-(length-1):]
            assert other==expected or other==expected+[expected[-1]],(actual,expected,other)
        else:
            assert other==[obs[0],*obs[-length:]],actual


def run(boundary,case,copies,seed,mode):
    d = root/f"{boundary}-{case}-{copies}-{seed}-{mode}"
    d.mkdir()
    inputs(d,boundary,case,copies,mode)
    width = 5+sum(widths[case])+13*copies
    ref = cpp if boundary=="box" else root/"sphere"
    model = ["-f","model.inp"]
    start = ["-s",str(seed),"-c","coords"]
    def invoke(label,cmd,path=d):
        with (path/(label+".log")).open("w") as log:
            subprocess.run(cmd,cwd=path,stdout=log,stderr=log,timeout=45,check=True)
    def solve(name,n,state,cut=None):
        args = [rust,*model,"--serial-neighbors","--out",name]
        for add in ["ac","D","ad","E","last"][:n]:
            args.extend(["-a",add])
        if cut is not None:
            args.extend(["--until",str(cut),"--export-cpp"])
        invoke(name,[*args,*state])
    def native(label):
        return ["-r",label+"/restart.rsdat"]
    def serial(label):
        return ["--import-cpp",label+"/restart.dat","--cpp-rng",label+"/rng_state"]
    def returned(label,cut,want,step):
        folder = d/label
        folder.mkdir()
        for name in ("restart.dat","rng_state"):
            shutil.copy(d/cut/name,folder)
        invoke("return",[ref,"-r","restart.dat","-s",str(seed)],folder)
        try:
            suffix(d/want,folder,width,step,True)
        except AssertionError:
            with (folder/"DATA/copy_numbers_time.dat").open() as f:
                _,*actual = csv.reader(f)
            with (d/want/"copy_numbers_time.dat").open() as f:
                _,*data = csv.reader(f)
            for i in range(step+1,11):
                if data[i-11][1:]!=actual[i-step][1:]:
                    return f"counts-{i}"
                path = f"RESTARTS/rng_state{i}"
                if (folder/path).read_bytes()[:4996]!=(d/want/path).read_bytes()[:4996]:
                    return f"rng-{i}"
            return "frames"
        return "ok"
    def same(a,b):
        assert (d/a/"restart.rsdat").read_bytes()==(d/b/"restart.rsdat").read_bytes(),(a,b)
    invoke("cpp",[ref,*model,*start])
    solve("parent",0,start,1)
    solve("direct",5,native("parent"),10)
    solve("foreign",5,["--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1"])
    suffix(d/"direct",d/"foreign",width,1)
    previous = "parent"
    versions = []
    for n in range(1,6):
        name = f"p{n}"
        solve(name,n,native(previous),1)
        versions.append((d/name/"restart.rsdat").read_text().split()[1])
        solve(f"n{n}",5,native(name))
        same("direct",f"n{n}")
        solve(f"s{n}",5,serial(name))
        suffix(d/"direct",d/f"s{n}",width,1)
        previous = name
    immediate = returned("immediate","p5","direct",1)
    # Switch D before applying the final three files.
    solve("wait",2,native("parent"),3)
    solve("late",5,native("wait"),10)
    solve("late_in",5,serial("wait"))
    suffix(d/"late",d/"late_in",width,3)
    solve("ready",3,native("wait"),3)
    solve("expanded",4,native("ready"),3)
    solve("complete",5,native("expanded"),3)
    solve("cut",5,native("complete"),6)
    solve("resume",5,native("cut"))
    same("late","resume")
    later = returned("later","cut","late",6)
    def digest(label):
        return sha256((d/label/"restart.rsdat").read_bytes()).hexdigest()
    return [",".join(versions),*counts(d/"direct",copies,1),*counts(d/"late",copies,3),
            6,7,immediate,later,digest("direct"),digest("late")]


if __name__=="__main__":
    with (root/"rigid_sequence.tsv").open("w") as f:
        w = csv.writer(f,delimiter="\t",lineterminator="\n")
        w.writerow("boundary sites copies seed mode versions direct switches late late_switches native imports immediate later direct_sha late_sha".split())
        matched = 0
        for key in product(("box","sphere"),("two","mixed","state"),(1,12),(123,17),("keep","reopen")):
            row = run(*key)
            matched += row[-4:-2]==["ok","ok"]
            w.writerow([*key,*row])
            print(*key,*row[:-2])
            f.flush()
        assert matched==48,matched
