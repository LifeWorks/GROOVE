"""Compare compartment rate changes at native cuts and both serial boundaries."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import os
import shutil
import subprocess

from site_switch import cpp, rust, root
import compartment_transit as transit


def write_rates(path, expr, other, direction, rates=None):
    forward, reverse = transit.directions[direction]
    rows = [(expr,forward*10**7,reverse*10**7)]
    if rates:
        rows += [(line,*rates) for line in other]
    text = "".join(f"    {expr}\n    onRate3Dka = {on}\n    offRatekb = {off}\n"
                   for expr,on,off in rows)
    path.write_text("start reactions\n"+text+"end reactions\n")


def prepare_pairs(d, shape, case):
    d.mkdir()
    base = Path("sample_inputs/compartment")
    raw = Path("rust/tests/fixtures/compartment")/(shape+"_held.case")
    edits,coords,_ = raw.read_text().split("---\n",2)
    (d/"initial.txt").write_text(coords)
    for name,original in (("clat","clat"),("inr","clatComp")):
        (d/(name+".mol")).write_text((base/(original+".mol")).read_text().replace(original,name))
    lines = (base/"clath_compartment.inp").read_text().splitlines()
    for row in edits.splitlines():
        index, text = row.split(" ",1)
        lines[int(index)] = text
    model = "\n".join(lines).replace("start parameters","start parameters\n    RNGwrite = 1")
    if case!="bound":
        model = model.replace("10000000", "1")
    (d/"model.inp").write_text(model+"\n")


def inspect(folder, label):
    lines = (folder/label/"restart.rsdat").read_text().splitlines()
    version = int(lines[0].split()[1])
    assert version in (17,46)
    _,step,n,_,watermark,bonds,*_ = map(int,lines[1].split())
    assert n == watermark == 2 and bonds in (0,1)
    return version,step,bonds


def prepare(d, mode, shape, case):
    if mode=="transfer":
        transit.prepare(d,shape,"both")
        first,last = {"inward":("closed","inward"),"outward":("closed","outward"),
                      "open":("closed","both"),"close":("inward","closed")}[case]
        middle_rates = last_rates = None
        cut = 3
    else:
        prepare_pairs(d,shape,case)
        first,last = "closed","both"
        middle_rates, last_rates = {
            "retune": ((100,0),(10**7,10**9)), "reopen": ((0,0),(10**7,0)),
            "bound": ((0,0),(0,10**9)), "slow": ((10,0),(100,0))
        }[case]
        cut = 1
    rows = [line.strip() for line in (d/"model.inp").read_text().splitlines() if "<->" in line and not line.lstrip().startswith("#")]
    transfer, = [line for line in rows if "compartment()" in line]
    pairs = [line for line in rows if line.startswith("inr(cd")]
    assert len(pairs)==(6 if mode=="pair" else 0)
    write_rates(d/"first",transfer,pairs,first,middle_rates)
    write_rates(d/"second",transfer,pairs,last,last_rates)
    return cut, first, last


def run(shape, case, seed):
    d = root/f"{shape}-{case}-{seed}"
    cut, first, last = prepare(d, mode, shape, case)
    args = ["-f","model.inp"]
    start = ["-s",str(seed),"-c","initial.txt"]
    edits = ["-a","first"]
    both = [*edits,"-a","second"]

    def invoke(label, cmd, path=d):
        with (path/(label+".log")).open("w") as f:
            subprocess.run(cmd,cwd=path,timeout=45,stdout=f,stderr=f,check=True)

    def simulate(label, options, until=10, export=False):
        invoke(label,[rust,*args,*options,"--until",str(until),"--out",label,
                      *(["--export-cpp"] if export else [])])
        return inspect(d,label)

    def native(where):
        return ["-r",where+"/restart.rsdat"]

    def serial(where):
        return ["--import-cpp",where+"/restart.dat","--cpp-rng",where+"/rng_state"]

    invoke("original",[cpp,*args,*start])
    initial = simulate("parent",start,1,True)
    middle = simulate("middle",[*edits,*native("parent")],cut,True)
    edited = simulate("edited",[*both,*native("middle")],cut,True)
    final = simulate("full",[*both,*native("middle")])
    simulate("staged",[*both,*native("edited")])
    simulate("later",[*both,*native("edited")],5,True)
    simulate("resume",[*both,*native("later")])
    for label in ("staged","resume"):
        assert (d/label/"restart.rsdat").read_bytes()==(d/"full/restart.rsdat").read_bytes()
    for label in ("middle","edited","later"):
        text = (d/label/"restart.dat").read_text().split(" TX1 ",1)[1]
        assert len(text.splitlines()[0].split())==9
        assert any(line.startswith("rMaxLimit = ") and " BR1 " in line for line in text.splitlines())
    for label in ("middle","edited"):
        simulate(label+"_serial",[*both,*serial(label)])
    simulate("foreign_middle",[*edits,"--import-cpp","RESTARTS/restart1.dat",
                               "--cpp-rng","RESTARTS/rng_state1","--cpp-stage","0"],cut)
    simulate("foreign",[*both,*native("foreign_middle")])
    for label in ("middle_serial","edited_serial","foreign"):
        for f in ("copy_numbers_time.dat","final_coords.xyz","trajectory.xyz","observables_time.dat"):
            assert (d/label/f).read_bytes()==(d/"full"/f).read_bytes(),(d,label,f)
        for i in range(cut+1,11):
            assert (d/label/f"RESTARTS/rng_state{i}").read_bytes()==(d/f"full/RESTARTS/rng_state{i}").read_bytes()

    def counts(path):
        with (path/"copy_numbers_time.dat").open() as f:
            return [r[1:] for r in list(csv.reader(f))[1:]]
    data = counts(d/"full")
    assert len(data)==11-cut
    if mode=="transfer":
        outside = [int(row[0]) for row in data]
        path = [int(row[0]) for row in counts(d/"middle")]
        assert first!="closed" or len(set(path))==1
        assert last!="inward" or outside==sorted(outside,reverse=True)
        assert last!="outward" or outside==sorted(outside)
        assert last!="closed" or len(set(outside))==1
        states = "".join(map(str,outside))
    else:
        states = "".join(str(sum(map(int,row[14:]))) for row in data)
    back = d/"back"
    back.mkdir()
    for name in ("restart.dat","rng_state"):
        shutil.copy(d/"edited"/name,back)
    invoke("return",[cpp,"-r","restart.dat","-s",str(seed)],back)
    actual = counts(back/"DATA")
    if len(actual)==len(data)+1 and actual[-2]==actual[-1]:
        actual.pop()
    same = int(actual==data)
    xyz = int((back/"DATA/final_coords.xyz").read_bytes()==(d/"full/final_coords.xyz").read_bytes())
    rng = int(all((back/f"RESTARTS/rng_state{i}").read_bytes()[:4996]==
                  (d/f"full/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(cut+1,11)))
    assert initial[0]==final[0]==17
    return [cut,middle[0],edited[0],states,2,2,1,same,xyz,rng,sha256((d/"full/restart.rsdat").read_bytes()).hexdigest()]


if __name__=="__main__":
    mode = os.environ["RATE_SET"]
    assert mode in ("transfer","pair")
    with (root/"compartment_rates.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("shape case seed cut middle edited states native marked foreign back_counts back_xyz back_rng sha256".split())
        grid = (transit.shapes,("inward","outward","open","close")) if mode=="transfer" else (
            ("pair1","pair2"),("retune","reopen","bound","slow"))
        mismatches=0
        for key in product(*grid,transit.seeds):
            print(*key)
            result=run(*key)
            w.writerow([*key,*result])
            out.flush()
            mismatches+=result[-4:-1]!=[1,1,1]
        assert mismatches==0,mismatches
