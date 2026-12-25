"""Check the mixed declaration ledger. Verify the actual tar members on PBS."""
from collections import Counter, defaultdict
from hashlib import sha256
from itertools import product
from pathlib import Path
import csv
import re
import sys
import tarfile

ROOT = Path(__file__).resolve().parent
CASES = ("before","after","middle","last","lead","trail","double","oneway")


def main():
    with (ROOT/"archive.tsv").open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    cases = [(f"{shape}-{kind}-{seed}",str(t))
             for shape,kind,seed,t in product(("box","sphere"),CASES,range(1,5),range(1,11))]
    assert [(r["case"],r["step"]) for r in rows] == cases
    stats = defaultdict(Counter)
    files = {}
    for row in rows:
        name,t = row["case"],row["step"]
        shape,kind,_ = name.split("-")
        assert row["writer"] == ("cpp" if shape=="box" else "sphere-cpp")
        binding = kind not in ("before","after")
        types = 4 if binding else 2
        forward = 2+int(binding)+int(kind=="double")
        back = int(binding)+int(kind!="oneway")
        n = types+1+int(binding)
        columns = "types reactions forward back edits transmit species pools"
        assert [int(row[k]) for k in columns.split()] == [types,forward+back,forward,back,0,0,n,n]
        labels = dict(pair.split() for pair in row["labels"].split(","))
        names = {"net"}
        if binding:
            names.add("bonds")
        if kind in ("middle","last","double"):
            names.add("up")
        if kind not in ("middle","last"):
            names.add("down")
        assert list(labels)==sorted(names)
        bonds = int(labels.get("bonds",0))
        assert bonds in (0,1)
        assert abs(int(labels["net"]))<=int(t)
        for label in ("up","down"):
            if label in labels:
                assert 0<=int(labels[label])-int(label=="down")<=int(t)
        stats[kind].update(rows=1,occupied=bonds,net=int(labels["net"]),
                           up=int(labels.get("up",0)),down=int(labels.get("down",0)))
        if t=="1":
            for path in ["parms.inp","initial.txt"]+[a+".mol" for a in "ABCDEF"[:types]]:
                files[name+"/"+path] = None
        for field,file in (("text",f"restart{t}.dat"),("gsl",f"rng_state{t}")):
            assert re.fullmatch("[a-f0-9]{64}",row[field])
            files[name+"/"+file] = row[field]
    if sys.argv[1:] == ["--archive"]:
        with tarfile.open(ROOT/"mixed.tar.gz","r|gz") as tar:
            for entry in tar:
                expected = files.pop(entry.name)
                assert entry.isfile() and entry.size>0
                data = tar.extractfile(entry).read()
                assert not expected or sha256(data).hexdigest()==expected
        assert not files
    else:
        assert len(sys.argv)==1
    print("case","rows","bound_rows","net_sum","up_sum","down_sum",sep="\t")
    for kind in CASES:
        s = stats[kind]
        print(kind,s["rows"],s["occupied"],s["net"],s["up"],s["down"],sep="\t")


if __name__ == "__main__":
    main()
