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
CASES = ("binding","conversion","single","zero","between","partner","reactant","product")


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
        types = 6 if kind=="between" else 3 if kind in CASES[-3:] else 4
        forward = 3 if kind=="between" else 2
        back = forward-int(kind=="single")
        n = types+forward
        columns = "types reactions forward back edits transmit species pools"
        assert [int(row[k]) for k in columns.split()] == [types,forward+back,forward,back,0,0,n,n]
        labels = dict(pair.split() for pair in row["labels"].split(","))
        assert list(labels) == (["bonds","net","pairs"] if kind=="between" else ["bonds","net"])
        assert set(labels.values()) <= {"0","1"}
        bonds = int(labels["bonds"])+int(labels.get("pairs",0))
        stats[kind].update(rows=1,occupied=int(bonds>0),bonds=bonds,net=int(labels["net"]))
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
    print("case","rows","bound_rows","live_bonds","net_positive",sep="\t")
    for kind in CASES:
        s = stats[kind]
        print(kind,s["rows"],s["occupied"],s["bonds"],s["net"],sep="\t")


if __name__ == "__main__":
    main()
