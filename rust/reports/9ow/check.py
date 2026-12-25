"""Verify the changed checkpoints and measure coordinate differences at both commits."""
from collections import Counter
import csv
from hashlib import sha256
from math import isfinite
from pathlib import Path
from zipfile import ZipFile

BASE = Path(__file__).resolve().parent
NAMES = ("before", "project", "after")


def table(path):
    with (BASE/path).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("first", "case", "label", "seed", "mode", "part"))


def native(a, b):
    assert a[0].split()[:2] == b[0].split()[:2] == ["NERDSS-RS", "44"]
    n = int(a[1].split()[3])
    assert a[1:3] == b[1:3] and a[n+3:] == b[n+3:]
    for x, y in zip(a[3:3+n], b[3:3+n]):
        left, right = x.split(), y.split()
        sites, remainder = divmod(len(left)-5, 4)
        end = 5+sites*3
        assert sites > 0 and remainder == 0 and len(left) == len(right)
        assert left[:2] == right[:2] and left[end:] == right[end:]
        for i in range(2, end):
            if left[i] != right[i]:
                yield ("center" if i < 5 else "offset", abs(float(left[i])-float(right[i])))


def serial(a, b):
    assert len(a) == len(b)
    for x, y in zip(a, b):
        if x != y:
            left, right = x.split(), y.split()
            if len(left) == 4:
                assert len(right) == 4 and left[:2] == right[:2] and left[3] == right[3]
                yield "serial_radius", abs(float(left[2])-float(right[2]))
                continue
            assert len(left) == len(right) == 3
            for s, t in zip(left, right):
                if s != t:
                    yield "serial_xyz", abs(float(s)-float(t))


def main():
    files = {name: table(name+".tsv") for name in NAMES}
    trees = table("review/trees.tsv")
    changes = table("review/differences.tsv")
    assert len(trees) == len(set(map(key, trees))) == 432
    assert sum(int(t["files"]) for t in trees) == 8160
    expected = {}
    for name, rows in files.items():
        assert list(map(key, trees)) == list(map(key, rows))
        for entry, row, ref in zip(trees, rows, files["before"]):
            assert entry["files"] == row["files"]
            assert all(row[k] == ref[k] for k in row if not k.endswith("_sha256"))
            expected[name, key(row)] = row["restart_sha256"]
    assert Counter(row["file"] for row in changes) == {"restart.rsdat": 432, "restart.dat": 48}
    assert len(set((key(row), row["file"]) for row in changes)) == 480
    groups = Counter(key(row) for row in changes)
    for row in trees:
        assert int(row["files"]) == int(row["common"])+groups[key(row)]
        assert all(int(row[k]) == groups[key(row)] for k in ("changed", "left", "right", "net"))
    with ZipFile(BASE/"review/changes.zip") as z:
        payload = {h: z.read(h) for h in z.namelist()}
        assert set(payload) == {row[n] for row in changes for n in NAMES}
        assert len(z.namelist()) == len(payload) == 504
        assert all(sha256(data).hexdigest() == h for h, data in payload.items())
    print("from\tto\tfield\tchanged_values\tmax_abs_nm")
    for first, second in (("before", "project"), ("project", "after"), ("before", "after")):
        totals, peaks = Counter(), Counter()
        for row in changes:
            assert row["seventh"] == row["before"] and row["eighth"] == row["after"]
            assert len({row[n] for n in NAMES}) == 3
            method = serial
            if row["file"] == "restart.rsdat":
                assert all(expected[n, key(row)] == row[n] for n in NAMES)
                method = native
            values = list(method(*(payload[row[n]].decode().splitlines() for n in (first, second))))
            assert values
            for label, value in values:
                assert isfinite(value)
                totals[label] += 1
                peaks[label] = max(value, peaks[label])
        for label in sorted(totals):
            print(first, second, label, totals[label], format(peaks[label], ".12g"), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
