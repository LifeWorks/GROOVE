"""Preserve the exact failing 9ka documents and all three successful continuations."""
import csv
from pathlib import Path
from zipfile import ZipFile

here = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")
log = (here/"original/344144.log.txt").read_text()
assert "saved.read(name+\"/\"+path)" in log and log.endswith("AssertionError\nexit=1\n")
assert (here/"original/summary.tsv").read_bytes() == (here.parent/"9ka/summary.tsv").read_bytes()
with ZipFile(here.parent/"9ka/cuts.zip") as z:
    for name in ("hold.inp", "restore.inp"):
        saved = z.read("A_empty_box/"+name)
        rate = b"B(y,x,b2,b1) -> 0\nrate = 0\n"
        assert saved.count(rate) == 1
        assert (here/"original"/name).read_bytes() == saved.replace(rate, rate[:-1]+b".0\n")

records = [("9ka","sinks","344281",216,504,1512), ("9kd","sources","344283",324,756,2268),
           ("9kg","added","344287",648,1584,4536)]
with (here/"receipts.tsv").open() as f:
    receipts = list(csv.DictReader(f, delimiter="\t"))
assert len(receipts) == len(records)
for (report, name, job, runs, components, outputs), receipt in zip(records, receipts):
    assert receipt["job"] == job and receipt["state"] == "F" and receipt["exit"] == "0"
    log = (here/(job+".log.txt")).read_text()
    assert log.startswith("Testing 0e94f674bb970bbbe1104bd624882addc7907991\nDriver 95195e71")
    assert log.endswith(f"{runs} continuations, {components} component digests, {outputs} output digests verified\nexit=0\n")
    assert (here/(name+".tsv")).read_bytes() == (here.parent/report/"summary.tsv").read_bytes()
    print(report, job, runs, components, outputs)
