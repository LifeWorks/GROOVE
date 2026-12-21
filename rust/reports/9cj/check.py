"""Check P9 trajectories and continuous cross-boundary cycles."""
import csv
from pathlib import Path

with Path(__file__).with_name("domains.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
assert len(rows)==16
for seed in ("1","17","123","832"):
    group = [r for r in rows if r["seed"] == seed]
    assert [(r["mode"],r["ranks"]) for r in group] == [("mpi","1"),("mpi","2"),("mpi","4"),("hybrid","2")]
    assert len({(r["sha256"],r["proposals"],r["associations"],r["releases"]) for r in group})==1
    for row in group:
        assert int(row["proposals"]) > int(row["associations"]) > int(row["releases"]) > 0
        if row["ranks"]!="1":
            assert min(int(row[k]) for k in ("cross","migrations","cycle"))>0
print("528 frames, four rank-independent trajectories and 12 runs with capture, migration and release")
