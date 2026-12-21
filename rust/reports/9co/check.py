"""Verify every translated full, reversed and partial MPI reply."""
import csv
from pathlib import Path

with Path(__file__).with_name("peer.tsv").open() as f:
    rows = [tuple(map(int, r)) for r in list(csv.reader(f, delimiter="\t"))[1:]]
assert rows == [
    (size, peer, step, *((2, 1, 579) if step == 3 else (63, 62, 25284)))
    for size in (2, 3, 4) for step in range(1, 5) for peer in range(1, size)
]
print("24 C++ replies across three MPI configurations")
