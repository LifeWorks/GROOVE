"""Check the aggregate table and optionally re-read all archived or live rank files."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
import zipfile
import measure as m


def verify(arg=None):
    table = m.here/"rates.tsv"
    manifest = "".join(sha256((m.here/name).read_bytes()).hexdigest()+"  "+name+"\n"
                       for name in ("rates.tsv", "rank-files.zip"))
    assert manifest == (m.here/"tables.sha256").read_text()
    with table.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == 736
    assert sum(int(r["last"])-int(r["first"])+1 for r in rows) == 6592
    fields = "shards history weighted previous births deaths bonds breaks".split()
    totals = [sum(int(r[k]) for r in rows) for k in fields]
    assert totals == [14816, 3592, 2990, 74, 1330, 938, 138, 206]
    assert max(float(r["error"]) for r in rows) <= 6e-15
    by = {}
    for r in rows:
        key = r["shape"], r["parent"], int(r["seed"]), r["case"]
        assert key not in by and r["variant"] == "dynamic"
        assert int(r["job"]) == m.jobs[key[:2]]
        assert int(r["shards"]) == max(int(r["last"])-int(r["first"]), 1)*int(r["ranks"])
        by[key] = r
    for (shape, mode), job in m.jobs.items():
        for seed in m.seeds:
            for label, _, ranks, _, _, start, stop, _, _ in m.rates.layouts:
                r = by[shape, mode, seed, label]
                assert [int(r[k]) for k in ("ranks", "first", "last")] == [ranks, start, stop]
                if shape == "sphere":
                    other = by["box", mode, seed, label]
                    assert float(r["position_error_nm"]) < 2e-15
                    assert all(r[k] == other[k] for k in fields+[
                        "counts_sha256", "observations_sha256", "changes_sha256"])
                else:
                    assert r["position_error_nm"] == "-"
                if label in m.rates.peers:
                    other = by[shape, mode, seed, m.rates.peers[label]]
                    if other["first"] == r["first"] and other["last"] == r["last"]:
                        assert all(other[k] == r[k] for k in r if k.endswith("_sha256"))
    with zipfile.ZipFile(m.here/"rank-files.zip") as archive:
        assert len(archive.namelist()) == len(set(archive.namelist())) == 23812
        if arg:
            assert m.replay(zipfile.Path(archive)) == table.read_text()
            print("All 14,816 archived rank files replayed")
    if arg and arg != "--packed":
        assert m.replay(Path(arg).resolve()) == table.read_text()
        print("Live rank files replayed")
    print("736 segments, 6592 frames, 1330 births, 938 losses, 2990 weighted contacts")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [--packed | PBS_ROOT]")
    verify(sys.argv[1] if len(sys.argv)>1 else None)
