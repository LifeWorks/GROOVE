"""Verify the 200-step packaged runs and the four PSFs per run."""
import csv
import re
import sys
from pathlib import Path

import affinity

if not __debug__:
    raise RuntimeError("Do not run with -O")
here = Path(__file__).resolve().parent
pbs = Path(sys.argv[1]) if len(sys.argv) == 2 else None


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


models = [r["input"] for r in rows(here.parent / "9cr/suite.tsv")]
order = [(name, seed) for seed in ("1", "17", "123", "4096") for name in models]
assert len(set(order)) == len(order) == 92
traces = rows(here / "continuation.tsv")
joined = rows(here / "downstream.tsv")
sections = rows(here / "psf.tsv")
for table in (traces, joined):
    assert [(r["input"], r["seed"]) for r in table] == order
assert all(r["exit"] == "0" and re.fullmatch("[a-f0-9]{64}", r["sha256"]) for r in traces)
assert [sum(int(r[k]) for r in joined) for k in ("counts", "histograms", "xyz", "atoms")] == [
    704, 704, 280, 253028]
assert len(sections) == 368
for i, pair in enumerate(order):
    group = sections[4*i:4*i+4]
    assert all((r["input"], r["seed"]) == pair for r in group)
    assert [r["segment"] for r in group] == ["full", "first", "last", "readback"]
    for field in ("molecules", "complexes", "atoms", "bonds"):
        assert group[0][field] == group[1][field]
    assert group[3]["atoms"] == joined[i]["atoms"]
    assert all(0 <= int(r["complexes"]) <= int(r["molecules"]) <= int(r["atoms"]) for r in group)
if pbs:
    jobs = {r["test"]: pbs/(r["job"]+".bcm11") for t in ("jobs", "supplement")
            for r in rows(here / (t+".tsv"))}
    assert len(set(jobs.values())) == 44
    before = pbs / "316853.bcm11"
    for folder, rev, package in (
        (before, "f39e5a9548cbc227038b489cb3a0a1a497856b57", "316809.bcm11"),
        (jobs["continuation"], "5a6f5469f20291b8dca08da0e80180004e78878f", jobs["package"].name),
    ):
        line = f"Testing {rev} from {package}"
        log = (folder/"job.log").read_text().splitlines()
        assert log[-1] == "exit=0" and line in log
        downstream = (jobs["downstream"]/"job.log").read_text().splitlines()
        assert downstream[-1] == "exit=0" and line in downstream
    keys = ("input", "seed", "exit", "sha256")
    def signatures(table):
        return [tuple(row[k] for k in keys) for row in table]
    assert signatures(rows(before/"results.tsv")) == signatures(traces)
    for stage, source, archived in (("continuation", "results", "continuation"),
                                    ("downstream", "results", "downstream"),
                                    ("downstream", "psf", "psf")):
        assert (jobs[stage]/(source+".tsv")).read_bytes() == (here/(archived+".tsv")).read_bytes()
assert [sum(int(r[k]) for r in sections) for k in ("atoms", "bonds")] == [1000318, 349440]
affinity.check(jobs["domain_scale"] if pbs else None)
print("92 continuous/split runs, 253028 PDB atoms and 368 PSFs with 1000318 atoms and 349440 bonds")
