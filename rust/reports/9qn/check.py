"""Check archived full-precision streams against the two per-cut digests."""
import argparse
import csv
from hashlib import sha256
import json
import math
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

PREV = Path(__file__).resolve().parents[1]/"9qm"


def read(file):
    with (PREV/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def member(r, k):
    return "/".join((r["case"], r["cut"], r["mode"], k+".txt"))


def capture(path, root, records):
    job, = read("queue.tsv")
    receipt, = read("receipts.tsv")
    assert job["job"] == receipt["job"] == "349239" and receipt["exit"] == "0"
    source = root/(job["job"]+".bcm11")
    assert (source/"job.log").read_text().splitlines()[-1] == "exit=0"
    with ZipFile(path, "x", ZIP_DEFLATED) as z:
        for r in records:
            d = source/r["case"]/f'{r["mode"]}-{r["cut"]}-one'
            data = (d/"particles-0.tsv").read_bytes().split(b"\n", 1)[1]
            z.writestr(member(r, "domains"), data)
            rows = []
            for t in range(int(r["cut"])+1, 11):
                items = json.loads((d/f"COMPLEXES/0_{t}.json").read_text())
                for obj in sorted(json.dumps(item, sort_keys=True) for item in items):
                    rows.append(f"{t}\t{obj}\n")
            z.writestr(member(r, "complexes"), "".join(rows))


def pairs(z, group, field):
    streams = []
    for r in group:
        data = z.read(member(r, field))
        assert sha256(data).hexdigest() == r[field]
        streams.append(data.decode().splitlines())
    assert len(streams[0]) == len(streams[1])
    for a, b in zip(*streams):
        yield a.split("\t"), b.split("\t")


def distance(p, q):
    assert len(p) == len(q) and all(math.isfinite(v) for v in (*p, *q))
    return max(abs(x-y) for x, y in zip(p, q))


def verify(z, group):
    native, text = group
    assert native["mode"] == "native" and text["mode"] == "text"
    name, cut = native["case"], native["cut"]
    assert text["case"] == name and text["cut"] == cut
    changed = predicted = rows = 0
    center = offset = absolute = coords = rotation = 0.
    for a, b in pairs(z, group, "domains"):
        assert a[:3] == b[:3] and a[6] == b[6]
        rows += 1
        p, q = [list(map(float, r[3:6])) for r in (a, b)]
        center = max(center, distance(p, q))
        left, right = [r[7].split("|") for r in (a, b)]
        assert len(left) == len(right)
        if a[0] == cut:
            assert p == q
        for x, y in zip(left, right):
            u, v = x.split(","), y.split(",")
            assert u[3:] == v[3:]
            dx, dy = [list(map(float, row[:3])) for row in (u, v)]
            offset = max(offset, distance(dx, dy))
            for c, d, e, f in zip(p, q, dx, dy):
                absolute = max(absolute, abs((c+e)-(d+f)))
                if a[0] == cut and e != f:
                    changed += 1
                    predicted += (c+e)-c == f
    for (ta, a), (tb, b) in pairs(z, group, "complexes"):
        assert ta == tb
        x, y = json.loads(a), json.loads(b)
        for key in ("coords", "rotations"):
            u, v = x.pop(key), y.pop(key)
            assert len(u) == len(v)
            for p, q in zip(u, v):
                if key == "rotations":
                    err = min(distance(p, q), distance(p, [-j for j in q]))
                    rotation = max(rotation, err)
                else:
                    coords = max(coords, distance(p, q))
        assert x == y
    print(name, cut, rows, changed, predicted,
          *(f"{v:.12g}" for v in (center, offset, absolute, coords, rotation)), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--capture", type=Path)
    args = parser.parse_args()
    records = [r for r in read("rigid_origins.tsv") if r["part"] == "one"]
    assert len(records) == 28
    if args.capture:
        capture(args.archive, args.capture, records)
    print("case\tcut\tmembers\tchanged\treconstructed\tcenter\toffset\tabsolute\tcoords\trotation")
    with ZipFile(args.archive) as archive:
        assert sorted(archive.namelist()) == sorted(member(r, k) for r in records for k in ("domains", "complexes"))
        for i in range(0, len(records), 2):
            verify(archive, records[i:i+2])
