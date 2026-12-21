"""Recheck original PBS outputs for the common P11 source revision."""
import csv
from pathlib import Path
import sys

here=Path(__file__).resolve().parent
pbs=Path(sys.argv[1])
revision="a3235bc8ff24f518556863d47bfc1e003f481b06"
def folder(n):
    return pbs/f"316{n}.bcm11"
for n in range(654,683):
    if n==658:
        continue
    log=(folder(n)/"job.log").read_text()
    assert "Testing "+revision in log and log.splitlines()[-1]=="exit=0",n
    if n==661:
        assert sum(int(line.split()[3]) for line in log.splitlines() if line.startswith("test result: ok."))==464
    if n==662:
        assert "Offline serial build and native continuation passed" in log
with (here.parent/"9ce/regression.tsv").open() as f:
    legacy=list(csv.DictReader(f,delimiter="\t"))
ids=[665,666,667,668,669,661,670,671,664,*range(672,682)]
assert len(ids)==len(legacy)
pairs=[(i,r["table"],r["archive"]) for i,r in zip(ids,legacy) if r["archive"]!="-"]
pairs.extend([(665,"contests.tsv","9cd/contests.tsv"),(666,"edits.tsv","9by/edits.tsv"),
              (666,"bytes.tsv","9cg/bytes.tsv"),(670,"events.tsv","9bu/events.tsv"),
              (682,"point_observables.tsv","9cf/point_observables.tsv"),
              (663,"candidates.tsv","9bo/candidates.tsv"),(660,"neighbors.tsv","9ch/neighbors.tsv"),
              (659,"space.tsv","9ci/space.tsv"),(657,"domains.tsv","9cj/domains.tsv"),
              (656,"traffic.tsv","9cl/traffic.tsv"),(654,"timings.tsv","9cl/timings.tsv"),
              (655,"intervals.tsv","9cl/intervals.tsv")])
pairs.extend((655,f"metrics-{n}.tsv","9cl/metrics.tsv") for n in (1,2,4))
for n,name,ref in pairs:
    assert (folder(n)/name).read_bytes()==(here.parent/ref).read_bytes(),(n,name,ref)
print(f"28 PBS jobs, 464 functional tests, {len(pairs)} archived table comparisons")
