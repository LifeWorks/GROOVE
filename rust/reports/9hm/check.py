"""Validate independent catalytic, plain, free and competing release branches."""
from collections import Counter
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys
import measure as m


def check(root):
    path = m.here/"rates.tsv"
    assert (m.here/"tables.sha256").read_text() == sha256(path.read_bytes()).hexdigest()+"  rates.tsv\n"
    if root:
        assert m.table(root) == path.read_text()
    rows = m.read(path)
    expected = {}
    bound = Counter()
    recaptured = 0
    for group, job in m.jobs.items():
        variants = ("convert", "left", "right", "sink") if group=="point" else ("c", "q", "cr", "qr")
        grid = set(product(variants, ("catalytic", "release", "free", "mixed"), ("1", "17", "123", "832")))
        for r in rows:
            if r["group"] != group:
                continue
            key = tuple(r[k] for k in ("variant", "action", "seed"))
            grid.remove(key)
            v, action, _ = key
            assert int(r["job"])==job
            assert [int(r[k]) for k in ("cpp_exit", "cpp_counts", "cpp_xyz", "cpp_rng")] == [0, 1, 1, 1]
            data = [list(map(int, part.split(","))) for part in r["counts"].split("/")]
            assert len(data)==9 and data[0]==data[1]
            held = data[1][-1]
            bound[group] += held
            assert data[2][-1] == 0
            if action != "catalytic":
                assert all(row[-1]==0 for row in data[2:])
            def converted(row):
                if v == "sink":
                    return 1-row[0]-row[-1]
                if v == "convert":
                    return row[1]
                if v in ("left", "right"):
                    return row[1]+row[-1]-1
                return row[1 if v.startswith("c") else 3]
            changes = [converted(row) for row in data]
            capacity = 1 if group=="point" else 2
            assert changes == sorted(changes) and changes[0]==0 and changes[-1]<=capacity
            if action == "catalytic":
                recaptured += any(row[-1] for row in data[2:])
                for i in range(2, len(data)):
                    assert changes[i]-changes[i-1] == data[i-1][-1]
                    assert data[i][-1]+data[i-1][-1] <= 1
            if action == "release":
                assert changes[-1] == 0
            if action == "free":
                assert changes[2:] == [0 if held else capacity]+[capacity]*6
            if group != "point":
                physical = tuple(r[k] for k in ("counts","xyz_sha256","mt_sha256"))
                assert expected.setdefault(key, physical)==physical
        assert not grid
    assert len(rows)==192 and recaptured==16 and bound=={"point": 64, "trailing": 32, "leading": 32}
    print("192 catalytic histories, 384 native and 768 serial import checks, 192 stock returns, 1344 RNG samples")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]) if len(sys.argv)>1 else None)
