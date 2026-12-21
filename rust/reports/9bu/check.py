"""Every slab boundary must see both directions and exactly one event producer."""
import csv
from pathlib import Path

with Path(__file__).with_name("events.tsv").open() as f:
    rows = [tuple(map(int, r)) for r in list(csv.reader(f, delimiter="\t"))[1:]]
cycles = [(n, step) for n in (2, 3, 4) for step in range(1, 4*n-1)
          if min(step, 4*n-1-step) % 2 == 0]
assert [(n, t, r) for n, t, r, *_ in rows] == [(n, t, r) for n, t in cycles for r in range(n)]
for n, step in cycles:
    edge = min(step, 4*n-1-step) // 2
    group = [row[3:] for row in rows if row[:2] == (n, step)]
    assert tuple(map(sum, zip(*group))) == (1, 2, 2, 63)
    for rank, (producer, primary, replica, count) in enumerate(group):
        assert producer == (rank == edge)
        assert primary == replica == int(edge-1 <= rank <= edge)
        assert count >= primary
assert len(cycles) == 12
print("12 splits and 12 joins, 63 molecules per cycle")
