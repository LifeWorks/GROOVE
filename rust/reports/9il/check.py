"""Replay the rigid intervals, original starts and MPI layout controls."""
import csv
import gzip
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")
with (here/"original-starts.tsv").open() as file:
    starts = list(csv.reader(file, delimiter="\t"))
assert [int(seed) for seed, _ in starts] == list(range(20001,28193))
invalid = [int(seed) for seed, result in starts if result == "overlap"]
assert len(invalid) == 55 and invalid[0] == 20196
assert sum(status == "valid" for _, status in starts) == 8192-55
with (here.parent/"9ik/initial.tsv").open() as file:
    first = list(csv.reader(file, delimiter="\t"))
assert [int(r[0]) for r in first] == list(range(20001,20196))
assert all(len(row) == 65 for row in first)
assert "distributed seed 20196: overlapping free sites" in (here.parent/"9ik/335304.log.txt").read_text()
source = here/"metrics.tsv.gz"
with gzip.open(source, "rb") as stream:
    digest = sha256(stream.read()).hexdigest()
for job, layouts in [(335318, [1,2]), (335329, [1,2,4])]:
    log = (here/f"{job}.log.txt").read_text()
    assert re.findall(r"^([0-9a-f]{64})  .*metrics-[124]\.tsv$", log, re.M) == [digest]*len(layouts)
    for n in layouts:
        assert f"ranks {n} first_owner_sum {8192*min(2,n)} " in log
    if job == 335318:
        assert "distributed seed 20001: No such file" in log and log.endswith("exit=1\n")
    else:
        assert "cross 2001 linked 1405 release 4217 replays 0" in log and log.endswith("exit=0\n")
result = subprocess.check_output([sys.executable, "-B", str(here.parent/"9ik/compare.py"), str(source)])
assert result == (here/"intervals.tsv").read_bytes() and len(result.splitlines()) == 14
print("55 invalid original starts, 195 original rows, 8192 paired seeds, 3 layouts, 13 intervals")
