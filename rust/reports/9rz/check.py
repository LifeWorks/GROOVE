"""Compare independent session-directory probes to both the old and production tables."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
PROD = ROOT.parent / "9qa"


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


probes = read(ROOT/"queue.tsv")
assert len(probes)==5
assert {r["test"] for r in probes}=={"9on_initial","9pf_initial","9pk_dynamic","9pt_contact","9pt_birth"}
results = {}
for parent in (ROOT,PROD):
    results[parent] = {r["test"]:r for r in read(parent/"receipts.tsv")}
raw = {(r["test"],r["file"]):r for r in read(
    Path(sys.argv[1]) if len(sys.argv)>1 else PROD/"tables.tsv")}
print("test","probe","original","file","rows","sha256",sep="\t")
n = 0
for probe in probes:
    test = probe["test"]
    original, = (r for r in read(PROD/"queue.tsv") if r["test"]==test)
    assert original["script"]==probe["script"]
    assert probe["variables"]==original["variables"]+",OMPI_MCA_orte_tmpdir_base=/tmp"
    a,b = results[ROOT][test],results[PROD][test]
    assert a["job"]==probe["job"] and b["job"]==original["job"]
    assert all(r["exit"]=="0" and r["state"]=="F" for r in (a,b))
    assert a["limit"]==b["limit"] and a["cores"]==b["cores"]
    for ref in read(PROD/"references.tsv"):
        if ref["test"]!=test:
            continue
        name = ref["file"]
        data = (ROOT/test/name).read_bytes()
        assert data==(ROOT.parent/ref["source"]).read_bytes()
        entry = raw[test,name]
        assert entry["job"]==b["job"] and sha256(data).hexdigest()==entry["sha256"]
        print(test,a["job"],b["job"],name,len(data.splitlines())-1,entry["sha256"],sep="\t")
        n += 1
assert n==10
