"""Capture text and RNG pairs from independent and shared point declarations."""
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import csv
import gzip
import re
import subprocess
import sys
import tarfile

ROOT, CONTROL = map(Path, sys.argv[1:3])
ARCHIVE = Path("rust/reports/9qw/serial.tar.gz")
CASES = ("binding","conversion","single","zero","between","partner","reactant","product")
FREE_CASES = ("before","after","middle","last","lead","trail","double","oneway")


def add(tar,case,name,data):
    entry = tarfile.TarInfo(f"{case}/{name}")
    entry.size = len(data)
    tar.addfile(entry,BytesIO(data))
    return sha256(data).hexdigest()


def prepare(src,folder,shape,kind,seed):
    prefix = f"{shape}-reverse-{seed}/nominal/"
    def original(name):
        return src.extractfile(prefix+name).read().decode()
    inp, block = original("parms.inp").split("start reactions\n")
    changes, end = block.split("end reactions")
    expression = "A(s) + B(s~U) <-> A(s) + B(s~P)"
    assert expression in changes and "observeLabel = net" in changes
    def bond(a,b,label):
        pair = f"{a} + {b} <-> {a[:-1]}!1).{b[:-1]}!1)"
        return (changes.replace(expression,pair).replace("observeLabel = net","observeLabel = "+label)
                .replace("offRatekb = 99.15","offRatekb = 1000000"))
    first = bond("C(s)","D(s)","bonds")
    centers = [-1,1,9,11]
    if kind in ("single","oneway"):
        changes = changes.replace("<->","->").replace("    offRatekb = 99.15\n","")
    if kind == "zero":
        changes = changes.replace("offRatekb = 99.15","offRatekb = 0")
    if kind in FREE_CASES:
        up = "    B(s~U) -> B(s~P)\n    rate = 2000000\n    observeLabel = up\n\n"
        down = "    B(s~P) -> B(s~U)\n    rate = 1000000\n    observeLabel = down\n\n"
        rules = {
            "before":down+changes,
            "after":changes+down,
            "middle":changes+up+first,
            "last":first+changes+up,
            "lead":down+first+changes,
            "trail":changes+first+down,
            "double":up+changes+down+first,
            "oneway":changes+down+first,
        }[kind]
        if kind in ("before","after"):
            centers = centers[:2]
    elif kind == "between":
        rules = first+changes+bond("E(s)","F(s)","pairs")
        centers.extend([-11,-9])
    elif kind in ("partner","reactant","product"):
        who = {"partner":"A(s)","reactant":"B(s~U)","product":"B(s~P)"}[kind]
        rules = changes+bond(who,"C(s)","bonds")
        centers = [-1,1,-3 if kind=="partner" else 3]
    else:
        rules = first+changes if kind=="binding" else changes+first
    if sys.argv[3:]==["9rw"]:
        for label in ("bonds","up","down"):
            rules = rules.replace("observeLabel = "+label,"observeLabel = net")
    names = "ABCDEF"[:len(centers)]
    lines = ""
    for i,(key,x) in enumerate(zip(names,centers),1):
        lines += f"ATOM  {i:5} COM    {key} {i:5}    {x:8.3f}{0.:8.3f}{0.:8.3f}\n"
        text = original("B.mol" if key=="B" else "A.mol").replace("Name = A","Name = "+key)
        (folder/(key+".mol")).write_text(text)
    assert lines.splitlines()[:2] == original("initial.txt").splitlines()
    (folder/"initial.txt").write_text(lines)
    inp = inp.replace("end molecules","".join(f"    {a} : 1\n" for a in names[2:])+"end molecules")
    (folder/"parms.inp").write_text(inp+"start reactions\n"+rules+"end reactions"+end)
    return names


def capture(src,dest,out,shape,kind,seed):
    app = "cpp" if shape=="box" else "sphere-cpp"
    case = f"{shape}-{kind}-{seed}"
    folder = ROOT/case
    folder.mkdir()
    names = prepare(src,folder,shape,kind,seed)
    for name in ["parms.inp","initial.txt"]+[a+".mol" for a in names]:
        add(dest,case,name,(folder/name).read_bytes())
    with (folder/"run.log").open("w") as log:
        subprocess.run([CONTROL/app,"-f","parms.inp","-c","initial.txt","-s",str(seed)],
                       cwd=folder,stdout=log,stderr=log,check=True,timeout=30)
    for t in range(1,11):
        data = (folder/f"RESTARTS/restart{t}.dat").read_bytes()
        rng = (folder/f"RESTARTS/rng_state{t}").read_bytes()
        assert len(rng)==5000 and int(re.search(rb"currItr\s*=\s*(\d+)",data)[1])==t
        reactions = data.split(b"#Reactions")[1].splitlines()[1].decode().split()
        labels = data.split(b"#Observables")[1].split(b"#")[0].decode().splitlines()[1:]
        assert int(labels[0]) == len(labels)-1
        pools = int(data.split(b"#counterArrays.bindPairList")[1].splitlines()[1])
        out.writerow([case,app,t,len(names),*reactions,pools,",".join(labels[1:]),
                      add(dest,case,f"restart{t}.dat",data),add(dest,case,f"rng_state{t}",rng)])


def main():
    protocol = sys.argv[3] if len(sys.argv)>3 else "9rg"
    assert protocol in ("9rg","9rq","9rw")
    cases = CASES if protocol=="9rg" else FREE_CASES
    with tarfile.open(ARCHIVE) as src, (ROOT/"archive.tsv").open("x") as records, \
            (ROOT/"mixed.tar.gz").open("xb") as file, gzip.GzipFile(fileobj=file,mode="wb",mtime=0) as z, \
            tarfile.open(fileobj=z,mode="w|") as dest:
        out = csv.writer(records,delimiter="\t",lineterminator="\n")
        out.writerow("case writer step types reactions forward back edits transmit species pools labels text gsl".split())
        for shape in ("box","sphere"):
            for kind in cases:
                print(shape,kind)
                for seed in range(1,5):
                    capture(src,dest,out,shape,kind,seed)
                records.flush()


if __name__ == "__main__":
    main()
