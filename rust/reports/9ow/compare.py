"""Recompute all worker signatures, then keep each distinct changed artifact."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

BASE = Path(__file__).resolve().parent
jobs = (347897, 348563, 348565, 348566, 348480)
names = ("seventh", "before", "project", "after", "eighth")
fields = "first case label seed mode part".split()


def signature(files):
    return sha256("".join(f"{h}  {n}\n" for n, h in sorted(files.items())).encode()).hexdigest()


def archive(root):
    tables = [BASE/"before.tsv", BASE/"project.tsv", BASE/"after.tsv"]
    assert tables[0].read_bytes() == (BASE.parent/"9lt/plane.tsv").read_bytes()
    paths = [root.parent/f"{j}.bcm11" for j in jobs]
    runs = []
    for folder, i in zip(paths, (0, 0, 1, 2, 2)):
        table = folder/"multi_workers.tsv"
        assert table.read_bytes() == tables[i].read_bytes()
        runs.append(list(csv.DictReader(table.open(), delimiter="\t")))
    assert all(len(run) == 432 for run in runs)
    saved = set()
    with (root/"differences.tsv").open("w") as f, (root/"trees.tsv").open("w") as g, \
            ZipFile(root/"changes.zip", "w") as z:
        diffs = csv.writer(f, delimiter="\t", lineterminator="\n")
        output = csv.writer(g, delimiter="\t", lineterminator="\n")
        diffs.writerow([*fields, "file", *names])
        output.writerow([*fields, "files", "changed", "common", "left", "right", "net"])
        for rows in zip(*runs):
            key = [rows[0][k] for k in fields]
            common = {k: v for k, v in rows[0].items() if not k.endswith("_sha256")}
            sets, unique = [], {}
            for row, folder in zip(rows, paths):
                assert {k: row[k] for k in common} == common
                sub = folder/"-".join(key[:-1])/key[-1]
                files = {}
                for path in sorted(sub.rglob("*")):
                    if path.is_file():
                        raw = path.read_bytes()
                        digest = sha256(raw).hexdigest()
                        files[path.relative_to(sub).as_posix()] = digest
                        unique[digest] = raw
                assert len(files) == int(row["files"])
                assert files["restart.rsdat"] == row["restart_sha256"]
                assert signature(files) == row["full_sha256"]
                sets.append(files)
            a, b, c, d, e = sets
            assert a == b and d == e and a.keys() == c.keys() == e.keys()
            changed = [k for k in a if len({a[k], c[k], e[k]}) > 1]
            for k in changed:
                digests = [tree[k] for tree in sets]
                diffs.writerow([*key, k, *digests])
                for h in digests:
                    if h not in saved:
                        info = ZipInfo(h)
                        info.compress_type = ZIP_DEFLATED
                        z.writestr(info, unique[h])
                        saved.add(h)
            output.writerow([*key, len(a), len(changed), len(a)-len(changed),
                             *(sum(x[k] != y[k] for k in a) for x, y in ((a, c), (c, e), (a, e)))])
            if key[-1] == "return":
                print("-".join(key[:-1]), len(saved))


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: compare.py PBS_RUN")
    archive(Path(sys.argv[1]))
