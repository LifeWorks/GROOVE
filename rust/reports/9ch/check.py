"""Reconstruct the six directed traffic patterns independently."""
import csv
from pathlib import Path

expected = []
for size in (1, 2, 4):
    for dst in range(size):
        others = set(range(size)) - {dst}
        rounds = [set(), {(dst - 1) % size}, {size - 1}, others if dst == 0 else set(),
                  {dst-1, dst+1} - {1} if dst != 1 else set(), set()]
        for step, incoming in enumerate(rounds):
            sources = incoming & others
            expected.append([size, dst, step, len(sources), sum(3 + 131*i + 17*dst for i in sources)])
with Path(__file__).with_name("neighbors.tsv").open() as f:
    assert [list(map(int,r)) for r in list(csv.reader(f,delimiter="\t"))[1:]] == expected
print("42 per-rank rounds, including idle participants and directed edges")
