"""Rebuild the changed columns using only committed data."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent


def read(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


old = {(r["test"], r["file"]):r for r in read(ROOT.parent/"9pa/comparison.tsv")}
new = {r["test"]:r for r in read(ROOT.parent/"9qa/receipts.tsv")}
complete = ROOT.parent/"9qa/comparison.tsv"
observed = {(r["test"],r["file"]):r for r in read(complete)} if complete.exists() else {}
tables = {(r["test"], r["file"]):r for r in read(ROOT/"tables.tsv")}
assert len(tables)==27
fields = {(r["test"], r["file"], r["field"]):r for r in read(ROOT/"fields.tsv")}
touched = defaultdict(set)
counts = defaultdict(Counter)
cells = set()
for r in read(ROOT/"values.tsv"):
    key = (r["test"], r["file"])
    i, name = int(r["row"]), r["field"]
    assert 1<=i<=int(tables[key]["rows"]) and name in tables[key]["columns"].split(",")
    assert (*key,i,name) not in cells
    cells.add((*key,i,name))
    touched[key].add(i)
    a,b = r["previous"],r["current"]
    assert a!=b
    c = counts[key+(name,)]
    c.update(changed=1)
    if name in ("history","histories","new_peer","later","remote"):
        assert int(a)>int(b)>=0
        c.update(delta=int(b)-int(a),decreases=1)
    else:
        assert name in ("files_sha256","histories_sha256")
        assert all(re.fullmatch(r"[0-9a-f]{64}",v) for v in (a,b))

totals = defaultdict(Counter)
assert counts.keys()==fields.keys()
for key,c in counts.items():
    r = fields[key]
    assert int(r["changed"])==c["changed"]
    for metric in ("decreases","increases","delta"):
        assert r[metric]==(str(c[metric]) if "delta" in c else "-")
    totals[key[-1]].update(c, tables=1)
for key,r in tables.items():
    assert int(r["changed"])==len(touched[key])
    assert set(r["columns"].split(","))=={k[2] for k in fields if k[:2]==key}
    assert not set(r["fixed"].split(",")) & set(r["columns"].split(","))
    assert old[key]["observed"]==r["old_sha256"]!=r["new_sha256"]
    assert old[key]["job"]==r["previous"]
    assert new[key[0]]["job"]==r["current"] and new[key[0]]["exit"]=="0"
    if observed:
        assert observed[key]["job"]==r["current"] and observed[key]["observed"]==r["new_sha256"]
assert sum(len(g) for g in touched.values())==1328
assert sum(int(r["rows"]) for r in tables.values())==4332
assert len(cells)==2043
print("field","tables","cells","delta",sep="\t")
for name,c in sorted(totals.items()):
    print(name,c["tables"],c["changed"],c.get("delta","-"),sep="\t")
