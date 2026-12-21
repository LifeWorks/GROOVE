"""Replay two rate changes around a live encounter or bond and two serial cuts."""
import csv
from hashlib import sha256
from itertools import product
import os
import shutil
import subprocess
from site_switch import cpp, rust, root
from wide_states import base, source, template, extras, pair


def samples(path, width, first, last, cpp_resume=False):
    with (path/"copy_numbers_time.dat").open() as f:
        labels, *series = csv.reader(f)
    frames = (path/"trajectory.xyz").read_bytes().splitlines()
    assert len(frames) % width == 0
    poses = [frames[i+2:i+width] for i in range(0,len(frames),width)]
    if cpp_resume:
        # C++ writes the cut row in the table only and repeats the end.
        assert series[-2]==series[-1] and poses[-2]==poses[-1]
        series.pop()
        poses.pop()
    assert len(series) == last-first+1 and len(poses) == len(series)-cpp_resume
    return labels, [row[1:] for row in series], poses


def compare(d, name, width, step, backup=False, baseline="full"):
    path = d/name
    want, counts, poses = samples(d/baseline,width,1,10)
    got, values, xyz = samples(path/"DATA" if backup else path,width,step,10,backup)
    matches = [want==got, counts[step-1:]==values, poses[step-1+backup:]==xyz,
               (d/baseline/"final_coords.xyz").read_bytes()==
               ((path/"DATA" if backup else path)/"final_coords.xyz").read_bytes(),
               all((path/f"RESTARTS/rng_state{i}").read_bytes()[:4996]==
                   (d/baseline/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(step+1,11))]
    return "ok" if all(matches) else "+".join(key for key,ok in zip(("labels","counts","xyz","final","rng"),matches) if not ok)


def replay(d, ref, seed, width, edits, repeated=False):
    def invoke(label, cmd, where=d):
        with (where/(label+".log")).open("w") as log:
            subprocess.run(cmd,cwd=where,stdout=log,stderr=log,timeout=45,check=True)

    def back(label, cut, step):
        folder = d/label
        folder.mkdir()
        for name in ("restart.dat","rng_state"):
            shutil.copy(d/cut/name,folder)
        invoke("return",[ref,"-r","restart.dat","-s",str(seed)],folder)
        return compare(d,label,width,step,True)

    def resume(label, file, rng, extra=()):
        invoke(label,[*options,"--import-cpp",file,"--cpp-rng",rng,*extra,"--out",label])
        return compare(d,label,width,1)

    args = ["-f","model.inp"]
    start = ["-s",str(seed),"-c","coords"]
    opts = [rust,*args,"--serial-neighbors"]
    invoke("cpp",[ref,*args,*start])
    invoke("parent",[*opts,*start,"--until","1","--out","parent"])
    foreign = samples(d/"DATA",width,0,11)
    local = samples(d/"parent",width,0,1)
    assert foreign[0]==local[0] and foreign[1][:2]==local[1] and foreign[2][:2]==local[2]
    assert (d/"RESTARTS/rng_state1").read_bytes()[:4996]==(d/"parent/RESTARTS/rng_state1").read_bytes()[:4996]
    initial = ["-r","parent/restart.rsdat"]
    middle = [*opts,"-a",edits[0]]
    options = [*middle,"-a",edits[1]]
    invoke("middle",[*middle,*initial,"--until","1","--export-cpp","--out","middle"])
    invoke("zero",[*options,*initial,"--until","1","--export-cpp","--out","zero"])
    invoke("full",[*options,*initial,"--out","full"])
    invoke("staged",[*options,"-r","middle/restart.rsdat","--out","staged"])
    invoke("cut",[*options,"-r","zero/restart.rsdat","--until","4","--export-cpp","--out","cut"])
    invoke("resume",[*options,"-r","cut/restart.rsdat","--out","resume"])

    def archive(label):
        return (d/label/"restart.rsdat").read_bytes()
    versions = [archive(label).split()[1].decode() for label in ("middle","zero","cut")]
    counts = samples(d/"full",width,1,10)[1]
    extra = []
    if repeated:
        cmd = [*options, "--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1",
               "--until","1","--out","ambiguous"]
        with (d/"ambiguous.log").open("w") as log:
            assert subprocess.run(cmd,cwd=d,stdout=log,stderr=log,timeout=45).returncode!=0
        assert "ambiguous rigid rate history" in (d/"ambiguous.log").read_text()
        extra = ["--cpp-stage","0"]
    return [*versions, counts, sha256(archive("full")).hexdigest(),
            int(archive("staged")==archive("full")), int(archive("resume")==archive("full")),
            resume("foreign","RESTARTS/restart1.dat","RESTARTS/rng_state1",extra),
            resume("edited","middle/restart.dat","middle/rng_state"),
            resume("marked","zero/restart.dat","zero/rng_state"),
            back("immediate","zero",1),back("later","cut",4)]


def run(boundary, n, seed, case):
    d = root/f"{boundary}-{n}-{seed}-{case}"
    d.mkdir()
    ref = cpp if boundary=="box" else root/"sphere"
    model = base.replace("1000000000.0","0")
    if case!="release":
        model = model.replace("10000000.0","1")
    if boundary=="sphere":
        model = model.replace("WaterBox = [321.47, 321.47, 321.47]","isSphere = true\n    sphereR = 100")
    (d/"model.inp").write_text(model)
    (d/"A.mol").write_text(template+"\n"+"\n".join(extras[:n-2])+"\n")
    (d/"coords").write_bytes(source.with_suffix(".txt").read_bytes())
    edits = {"fast":("weak","cycle"),"macro":("cycle","converted"),
             "reopen":("stop","cycle"),"release":("stop","unbind")}[case]
    for name,on,off in [("weak","100","0"),("cycle","1e7","1e9"),("stop","0","0"),
                        ("unbind","0","1e9"),("converted","100","1e6")]:
        a,b = ("onRate3DMacro","offRateMacro") if name=="converted" else ("onRate3Dka","offRatekb")
        (d/name).write_text(f"start reactions\n    {pair}\n    {a} = {on}\n    {b} = {off}\nend reactions\n")
    row = replay(d,ref,seed,2*n+4,edits)
    row[3] = "".join(c[-1] for c in row[3])
    return row


def conditional(boundary, case, seed, mode):
    from conditional_join import prepare, widths
    d = root/f"{boundary}-{case}-{seed}-{mode}"
    d.mkdir()
    prepare(d,boundary,case,None)
    formulas = [line.strip() for line in (d/"model.inp").read_text().splitlines() if "<->" in line]
    assert len(formulas)==9
    # The A+C and C+B records both predate the competing A+B join.
    edits = {"stop":((1,"0"),(2,"0")), "keep":((1,"1e4"),(2,"100")),
             "retune":((3,"100"),(4,"1e4")), "reopen":((1,"0"),(1,"1e4")), "repeat":((1,"0"),(1,"1"))}[mode]
    names = ("first","second")
    for name,(index,on) in zip(names,edits):
        # Two occupied alternatives can apply at the same time. Change
        # both rows of a product together so their rates still agree.
        indices = {3:(3,7),4:(4,5)}.get(index,(index,))
        rules = "".join(f"    {formulas[i]}\n    onRate3Dka = {on}\n    offRatekb = 0\n" for i in indices)
        (d/name).write_text("start reactions\n"+rules+"end reactions\n")
    row = replay(d,cpp if boundary=="box" else root/"sphere",seed,5+sum(widths[case]),names,mode=="repeat")
    row[3] = "".join(str(sum(map(int,c[-3:]))) for c in row[3])
    return row


if __name__=="__main__":
    suite = os.environ["SUITE"]
    if suite=="conditional_edits":
        grid = (("two","three","mixed","all","state"),(123,17),("stop","keep","retune","reopen","repeat"))
        execute = conditional
    else:
        assert suite=="rigid_rates"
        grid = ((2,4,7),(123,17,1,832),("fast","macro","reopen","release"))
        execute = run
    with (root/(suite+".tsv")).open("w") as table:
        w = csv.writer(table,delimiter="\t",lineterminator="\n")
        w.writerow("boundary sites seed case middle zero cut bonds sha256 staged resume foreign edited marked immediate later".split())
        passed = 0
        cases = list(product(("box","sphere"),*grid))
        for key in cases:
            row = execute(*key)
            print(*key,*row[:4],*row[-7:])
            w.writerow([*key,*row])
            table.flush()
            passed += row[-7:]==[1,1,"ok","ok","ok","ok","ok"]
        assert passed==len(cases),passed
