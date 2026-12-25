"""Separate inter-product bond order from any other change after a text save."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from hashlib import sha256
import csv
import re
import tarfile
from point_contact_exchange import RUN, run, incoming

BASE = Path("rust/reports/9rg")
COLS = "case variant end step bonds marker cut tail direct_sha256 restored_sha256 final_sha256 resumed_sha256".split()


def snapshot(path):
    return (path/"restart.rsdat").read_bytes()


def digest(data):
    return sha256(data).hexdigest()


def classify(a,b,folder,archive):
    if a==b:
        return "same"
    for name,data in (("direct",a),("read",b)):
        archive.writestr(ZipInfo(f"{folder}/{name}.rsdat"),data,compress_type=ZIP_DEFLATED)
    left,right = a.splitlines(),b.splitlines()
    if left[0].split()[:2]!=right[0].split()[:2] or len(left)!=len(right):
        return "other"
    differences = [(l,r) for l,r in zip(left[1:],right[1:]) if l!=r]
    if len(differences)!=2:
        return "other"
    edges = {b"2 0 3 0",b"4 0 5 0"}
    return "order" if all(set(pair)==edges for pair in differences) else "other"


def prepare(source,tar,case,mode,end):
    source.mkdir()
    for name in ["parms.inp","initial.txt"]+[a+".mol" for a in "ABCDEF"]:
        (source/name).write_bytes(tar.extractfile(case+"/"+name).read())
    path = source/"parms.inp"
    text = path.read_text()
    if mode=="plain":
        start = text.index("    A(s) + B(s~U)")
        stop = text.index("    E(s) + F(s)")
        text = text[:start]+text[stop:]
    if end==40:
        assert "nItr = 11" in text
        text = text.replace("nItr = 11","nItr = 41")
    path.write_text(text)


def test(root,case,mode,end,tar,archive):
    label = f"{case}-{mode}-{end}"
    src = root/label
    prepare(src,tar,case,mode,end)
    args = ["-s",case[-1],"-c","initial.txt"]
    full = run(src,src/"full",end,args)
    final = snapshot(full)
    for t in range(1,11):
        with TemporaryDirectory(dir=root) as tmp:
            dest = Path(tmp)
            origin = incoming(full/"RESTARTS",t)
            text = origin[1].read_text()
            assert int(re.search(r"currItr\s*=\s*(\d+)",text)[1])==t
            bonds = sum(int(v) for v in text.split("#counterArrays.bindPairList")[1].splitlines()[2::2])
            marker = int(" PB1 " in text)
            direct = snapshot(run(src,dest/"direct",t,args))
            read = snapshot(run(src,dest/"read",t,origin))
            tail = snapshot(run(src,dest/"tail",end,origin))
            cut = classify(direct,read,f"{label}/{t}/cut",archive)
            continued = classify(final,tail,f"{label}/{t}/tail",archive)
            yield [case,mode,end,t,bonds,marker,cut,continued,digest(direct),digest(read),
                   digest(final),digest(tail)]


def main():
    failures = n = 0
    with tarfile.open(BASE/"mixed.tar.gz") as tar, TemporaryDirectory(dir="/tmp") as tmp, \
            ZipFile(RUN/"differences.zip","x") as archive, (RUN/"ordering.tsv").open("x") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(COLS)
        for mode in ("mixed","plain"):
            for end in (10,40):
                for shape in ("box","sphere"):
                    for seed in range(1,5):
                        case = f"{shape}-between-{seed}"
                        for row in test(Path(tmp),case,mode,end,tar,archive):
                            out.writerow(row)
                            n += 1
                            failures += row[6:8] != ["same","same"]
                    f.flush()
                    print(mode,end,shape,n,"cumulative differences",failures)
    assert n==320 and failures==0,(n,failures)


if __name__=="__main__":
    main()
