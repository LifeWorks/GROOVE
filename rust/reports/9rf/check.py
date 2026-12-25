"""Recheck all selected edits, saved hashes and reactivation refusals."""
import csv
from collections import Counter, defaultdict
from hashlib import sha256
from itertools import product
import math
from pathlib import Path
import re
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent


def rows(name):
    with (ROOT/name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check(z, row):
    base = "/".join(row[k] for k in ("case","source","start","elapsed"))
    assert row["source"] == "cpp" and row["start"] == row["elapsed"] == "1"
    assert row["edit"] == "stop" and row["active"] == "0"
    native = z.read(base+"/restart.rsdat")
    assert sha256(native).hexdigest() == row["edited_sha256"]
    assert len(z.read(base+"/rng_state")) == 5000
    text = z.read(base+"/restart.dat").decode()
    assert int(re.search(r"currItr\s*=\s*(\d+)",text)[1]) == 2
    lines = text.split("#All Molecules and coordinates")[1].split("#")[0].strip().splitlines()
    assert lines[0].split() == ["2","2"] and len(lines)==32
    assert lines[23].split()[-2:] == ["P","0"]
    a,b = (list(map(float,lines[i].split())) for i in (3,18))
    assert math.dist(a,b) == 1.9635090941188706 < 2.
    assert all(row[k]=="-" for k in ("returned_sha256","final_sha256","rng_sha256","restored"))


first,full = rows("first.tsv"),rows("stages.tsv")
assert len(first)==112 and len(full)==1152
for old,new in zip(first,full):
    assert old == {k:new[k] for k in old} and new["status"]=="continued"
expected = {(f"{shape}-{kind}-{seed}",source,str(t),edit,str(elapsed))
            for shape,kind,seed,source,t,edit,elapsed in product(
                ("box","sphere"),("back","equal-back","zero-back","reverse"),range(1,5),
                ("cpp","rust"),(1,4),("live","stop","near"),(0,1,3))}
refusals = set()
summary = defaultdict(Counter)
origins = {}
with ZipFile(ROOT/"refused.zip") as z:
    for row in full:
        key = tuple(row[k] for k in ("case","source","start","edit","elapsed"))
        expected.remove(key)
        assert origins.setdefault(key[:3],row["origin_sha256"])==row["origin_sha256"]
        for k,v in row.items():
            if k.endswith("_sha256") and v!="-":
                assert re.fullmatch("[a-f0-9]{64}",v)
        group = summary[key[1],key[3]]
        group.update(rows=1,immediate=int(key[4]=="0"),previous=int(row["previous"]))
        if row["status"] == "reactivation":
            check(z,row)
            refusals.add(key[0])
            group.update(refused=1)
            continue
        assert row["status"]=="continued" and "-" not in row.values()
        assert int(row["restored"])<=int(row["active"])
        group.update(continued=1,switched=int(row["switched"]),retained=int(row["restored"]))
    assert len(z.namelist()) == 6
assert not expected and len(origins)==128
assert refusals == {"box-back-4","box-equal-back-4"}
columns = ("rows","immediate","previous","continued","refused","switched","retained")
print("source","edit",*columns,sep="\t")
for key,values in sorted(summary.items()):
    print(*key,*(values[k] for k in columns),sep="\t")
