"""Recover initial and actual gaps from the retained PBS poses."""
import csv
from itertools import product
from math import dist
from pathlib import Path
import sys


def locations(row, site):
    delta = row["sites"].split("|")[site].split(",")
    return [float(row[k])+float(d) for k, d in zip("xyz", delta[:3])]


if __name__ == "__main__":
    root = Path(sys.argv[1])
    print("first\tlabel\tgap\tactual")
    for first, label, gap in product(("syn", "alt"), ("distinct", "shared", "silent"), ("1.005", "1.5")):
        with (root/f"{first}-{label}-{gap}"/"one/particles-0.tsv").open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 10 and [int(r["kind"]) for r in rows] == list(range(5))*2
        assert rows[5]["step"] == rows[-1]["step"] == "1"
        actual = dist(locations(rows[5], 0), locations(rows[-1], 1))
        print(first, label, gap, format(actual, ".12f"), sep="\t")
