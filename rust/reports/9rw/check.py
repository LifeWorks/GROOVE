"""Check the shared sums against independent labels, streams and optional original files."""
from collections import Counter, defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import sys
import tarfile

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def check_tar(stage, index):
    saved = {}
    with tarfile.open(ROOT.parent/stage/"mixed.tar.gz","r|gz") as tar:
        for entry in tar:
            case,name = entry.name.split("/")
            assert entry.isfile() and entry.name not in saved and entry.size>0
            raw = tar.extractfile(entry).read()
            assert case in index
            if name.startswith("restart"):
                row = index[case][int(name[7:-4])]
                assert sha256(raw).hexdigest()==row["text"]
                labels = raw.split(b"#Observables")[1].split(b"#")[0].strip().decode().splitlines()
                assert labels[0]==str(len(labels)-1) and ",".join(labels[1:])==row["labels"]
                state = raw.split(b"#All Molecules and coordinates")[1]
                raw = state.split(b"#Observables")[0]+state.split(b"#counterArrays.NLoops")[1]
            elif name.startswith("rng_state"):
                row = index[case][int(name[9:])]
                assert sha256(raw).hexdigest()==row["gsl"]
            elif name=="parms.inp":
                for label in (b"up",b"down",b"bonds"):
                    raw = raw.replace(b"observeLabel = "+label,b"observeLabel = net")
            else:
                assert name in ("initial.txt","A.mol","B.mol","C.mol","D.mol")
            saved[entry.name] = sha256(raw).hexdigest()
    return saved


def main():
    original = read(ROOT.parent/"9rq/archive.tsv")
    shared = read(ROOT/"archive.tsv")
    assert len(shared)==len(original)==640
    stats = defaultdict(Counter)
    refs,totals = defaultdict(dict),defaultdict(dict)
    for a,b in zip(original,shared):
        assert {k:v for k,v in a.items() if k not in ("labels","text")}=={
            k:v for k,v in b.items() if k not in ("labels","text")}
        case,t = a["case"],int(a["step"])
        assert t not in refs[case]
        refs[case][t]=a
        totals[case][t]=b
        kind = case.split("-")[1]
        counts = {k:int(v) for k,v in (p.split() for p in a["labels"].split(","))}
        init = int(kind in ("before","lead"))
        emitted = sum(counts.values())-int("down" in counts)+init
        assert b["labels"]==f"net {emitted}"
        stats[kind].update(rows=1,bound=counts.get("bonds",0),initial=init,
                           decrease=int("down" in counts)-init,total=emitted)
    if sys.argv[1:]==["--archive"]:
        a,b = check_tar("9rq",refs),check_tar("9rw",totals)
        assert len(a)==64*22+16*2+48*4
        assert a==b, [k for k in a if a[k]!=b.get(k)][:3]
    else:
        assert len(sys.argv)==1
    keys="rows bound initial decrease total".split()
    print("case",*keys,sep="\t")
    for name,c in sorted(stats.items()):
        print(name,*(c[k] for k in keys),sep="\t")


if __name__=="__main__":
    main()
