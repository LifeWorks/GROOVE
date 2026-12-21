"""Check per-step global invariants in the independent snapshot oracle."""
import csv
from pathlib import Path

with Path(__file__).with_name("space.tsv").open() as f:
    rows = [list(map(int, r)) for r in list(csv.reader(f, delimiter="\t"))[1:]]
sizes = [1, 2, 4, 8, 16]
assert [row[:3] for row in rows] == [[n, r, t] for n in sizes for r in range(n) for t in range(3)]
for n in sizes:
    frames = [[row[3:] for row in rows if row[0] == n and row[2] == t] for t in range(3)]
    assert frames[0] == frames[2]
    totals = [list(map(sum, zip(*frame))) for frame in frames]
    assert [[a,b,c] for a,b,g,c in totals] == [[13,12,5],[13,12,3],[13,12,5]]
    if n > 1:
        assert totals[0][2] > totals[1][2]
    if n >= 8:
        assert any(row[0] == 0 for row in frames[1])
print("93 rank frames, 15 global snapshots, 65 unique contacts")
