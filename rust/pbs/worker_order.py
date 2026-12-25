"""Verify point worker changes from native edge order and original PBS inventories."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

from plane_replay import split_order
from point_workers import fingerprint, signature

GROUPS = {"plane": (332377, 355491), "axial": (332422, 355508),
          "sphere": (332457, 355522), "offset": (332493, 355554)}
STAGES = ("9ig", "9ra")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digests():
    expected = {}
    for stage in STAGES:
        folder = Path("rust/reports") / stage
        jobs = {r["job"] for r in read(folder/"receipts.tsv")
                if r["state"] == "F" and r["exit"] == "0"}
        for row in read(folder/"tables.tsv"):
            if row["file"] == "workers.tsv" and row["job"] in jobs:
                expected[int(row["job"])] = row["sha256"]
    return expected


def edges(path):
    lines = path.read_bytes().splitlines(keepends=True)
    assert lines[0].startswith(b"NERDSS-RS 13 ")
    _, step, _, _, n, size, _, _ = map(int, lines[1].split())
    assert step == 10 and n == 26
    cut = 3+n
    block = lines[cut:cut+size]
    lines[cut:cut+size] = sorted(block)
    return block, b"".join(lines)


def compare(archive, task, reports, src, out):
    group, scenario, part = task
    paths = []
    for job, row in zip(GROUPS[group], reports):
        folder = src/f"{job}.bcm11"/scenario/part
        files = fingerprint(folder)
        assert len(files) == int(row["files"]) and signature(files) == row["full_sha256"]
        assert files["restart.rsdat"] == row["restart_sha256"]
        for name in files:
            archive(folder/name)
        paths.append((folder, files))
    (old, left), (new, right) = paths
    assert left.keys() == right.keys()
    diff = sorted(k for k in left if left[k] != right[k])
    marker, order, same = "-", "-", "-"
    if part in ("split", "cut"):
        marker = split_order(new)
        assert marker
        raw = (old/"restart.dat").read_bytes()
        line, = [r for r in raw.splitlines(keepends=True) if r.startswith(b"rMaxLimit = ")]
        assert b" PB1 " not in raw
        assert raw.replace(line, line[:-1]+marker+b"\n") == (new/"restart.dat").read_bytes()
        marker = marker.decode().strip()
        ok = diff == ["restart.dat"]
    else:
        assert part in ("imported", "return")
        tail = new.parent/"tail"/"restart.rsdat"
        archive(tail)
        prior, x = edges(old/"restart.rsdat")
        current, y = edges(new/"restart.rsdat")
        expected, _ = edges(tail)
        same = int(x == y)
        order = int(current == expected)
        ok = diff == ["restart.rsdat"] and prior != current and order and same
    out.writerow([*task, len(left), ",".join(diff), marker, order, same,
                  left["restart.rsdat"], right["restart.rsdat"], int(ok)])
    if not ok:
        print("inspect", task, diff, order, same)
    return ok


def verify(src, dest, archive):
    expected = digests()
    totals = Counter()
    with (dest/"edits.tsv").open("x") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("group case part files changed marker order normalized old current ok".split())
        for group, jobs in GROUPS.items():
            tables = []
            for job in jobs:
                path = src/f"{job}.bcm11"/"workers.tsv"
                assert sha256(path.read_bytes()).hexdigest() == expected[job]
                archive(path)
                tables.append(read(path))
            assert len(tables[0]) == len(tables[1])
            for a, b in zip(*tables):
                totals["rows"] += 1
                if a == b:
                    continue
                assert {k for k in a if a[k] != b[k]} <= {"full_sha256", "restart_sha256"}
                name = "-".join(a[k] for k in ("mode", "case", "seed", "order"))
                key = (group, name, a["part"])
                totals[a["part"]] += 1
                if not compare(archive, key, [a,b], src, out):
                    totals["unexpected"] += 1
    print(totals)
    assert totals == {"rows":3168, "split":62, "cut":62, "return":6, "imported":6}


def capture(src, dest):
    saved = set()
    with ZipFile(dest/"proof.zip", "x") as z:
        def archive(path):
            key = path.relative_to(src).as_posix()
            if key not in saved:
                z.writestr(ZipInfo(key), path.read_bytes(), compress_type=ZIP_DEFLATED)
                saved.add(key)
        verify(src, dest, archive)


if __name__ == "__main__":
    assert __debug__
    capture(Path(sys.argv[2]), Path(sys.argv[1]))
