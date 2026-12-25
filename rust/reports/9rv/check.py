"""Match all changed history tables with the reviewed job pairs."""
from collections import Counter
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["test"],row["file"]


prior = ROOT.parent/"9rp"
base = {key(r):r for r in read(prior/"tables.tsv")}
fixed = {r["test"] for r in read(ROOT.parent/"9ru/summary.tsv") if r["test"]!="all"}
remaining = {k for k in base if k[0] not in fixed}
assert len(remaining)==16
extra = {(f"9ic_planar_{name}","catalytic.tsv") for name in ("b","ab")}
old = {key(r):r for r in read(ROOT.parent/"9pa/comparison.tsv")}
final = ROOT.parent/"9qa/comparison.tsv"
current = {key(r):r for r in read(final)} if final.exists() else {}
jobs = {r["test"]:r for r in read(ROOT.parent/"9qa/receipts.tsv")}
fields = "segments steps shards affected changed previous current removed remote".split()
out = {}
for subset in ("population","rates","planar","additions"):
    folder = ROOT/subset
    summary = {r["test"]:r for r in read(folder/"summary.tsv")}
    total = summary.pop("all")
    group = Counter()
    for row in read(folder/"inputs.tsv"):
        k = key(row)
        if k in extra:
            extra.remove(k)
        else:
            remaining.remove(k)
            for col in ("previous","current","old_sha256","new_sha256","changed"):
                assert base[k][col]==row[col]
        assert row["old_sha256"]==old[k]["observed"]!=row["new_sha256"]
        assert old[k]["job"]==row["previous"]
        assert jobs[k[0]]["job"]==row["current"] and jobs[k[0]]["exit"]=="0"
        if current:
            assert current[k]["observed"]==row["new_sha256"] and current[k]["match"]=="0"
        data = summary.pop(k[0])
        assert data["removed"]==row["removed"] and data["segments"]==row["changed"]
        group.update({name:int(data[name]) for name in fields})
    assert not summary and all(group[k]==int(total[k]) for k in fields)
    out[subset] = group
assert not extra and not remaining
out["all"]=sum(out.values(),Counter())
print("subset",*fields,sep="\t")
for name,c in out.items():
    print(name,*(c[k] for k in fields),sep="\t")
