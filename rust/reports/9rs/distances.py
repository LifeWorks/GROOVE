"""Measure the original A/B product separations at the 17 refused cuts."""
import csv
from hashlib import sha256
import math
from pathlib import Path
import tarfile

ROOT = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def unbound(text):
    body = text.split("#All Molecules and coordinates")[1].split("#")[0]
    lines = iter(body.strip().splitlines())
    count = int(next(lines).split()[0])
    points = {}
    for i in range(count):
        next(lines)
        next(lines)
        xyz = tuple(map(float, next(lines).split()))
        assert len(xyz) == 3
        for _ in range(4):
            next(lines)
        site = next(lines).split()
        next(lines)
        if site[-1] == "1":
            next(lines)
        else:
            assert site[-1] == "0"
            points[chr(65+i)] = (site[-2], xyz)
        for _ in range(6):
            next(lines)
    return points


reference = ROOT.parent/"9rq"
digests = {(r["case"], r["step"]):r["text"] for r in rows(reference/"archive.tsv")}
refused = {f"{r['case']}/restart{r['step']}.dat":(r["case"], r["step"])
           for r in rows(ROOT/"exchange.tsv") if "overlapping free pair" in r["reason"]}
assert len(refused) == 17
observed = []
with tarfile.open(reference/"mixed.tar.gz", "r|gz") as tar:
    for entry in tar:
        if entry.name not in refused:
            continue
        key = refused.pop(entry.name)
        data = tar.extractfile(entry).read()
        assert sha256(data).hexdigest() == digests[key]
        pos = unbound(data.decode())
        assert pos["B"][0] == "P"
        close = {(a, b):math.dist(x, y) for a, (_, x) in pos.items()
                 for b, (_, y) in pos.items() if a < b and math.dist(x, y) < 2.0-1e-10}
        assert list(close) == [("A", "B")]
        observed.append((*key, "A", "B~"+pos["B"][0], format(close["A", "B"], ".12f"), "2"))
assert not refused
print("case", "step", "left", "right", "distance_nm", "sigma_nm", sep="\t")
for r in sorted(observed):
    print(*r, sep="\t")
