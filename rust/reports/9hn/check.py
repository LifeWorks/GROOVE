"""Verify the catalytic grid and optionally replay all archived shards."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
import zipfile
import measure as m


def distances(root, rows):
    error = 0.
    for r in rows:
        if r["shape"] != "box":
            continue
        frames = []
        for job in m.jobs.values():
            path = root/f"{job}.bcm11"/r["variant"]/r["seed"]/r["case"]
            table, _ = m.model.base.frames(path, None, int(r["ranks"]), int(r["first"]), int(r["last"]))
            frames.append(table)
        for step, points in frames[0].items():
            assert points.keys() == frames[1][step].keys()
            for i, (kind, state, xyz, partner) in points.items():
                k, s, p, mate = frames[1][step][i]
                assert (k, s, mate)==(kind, state, partner)
                error = max(error, max(abs(x-y) for x, y in zip(xyz,p)))
    print("Maximum absolute coordinate difference across shapes in nm", error)
    assert error < 1e-10


def check(arg):
    table = m.here/"rates.tsv"
    assert (m.here/"tables.sha256").read_text() == "".join(
        sha256((m.here/name).read_bytes()).hexdigest()+"  "+name+"\n" for name in ("rates.tsv","rank-files.zip"))
    with table.open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    assert len(rows) == 256
    assert sum(int(r["last"])-int(r["first"])+1 for r in rows) == 2992
    assert sum(max(1,int(r["last"])-int(r["first"]))*int(r["ranks"]) for r in rows) == 6832
    fields = "free coupled reverted restored bonds breaks history".split()
    assert [sum(int(r[k]) for r in rows) for k in fields] == [768,204,92,2376,1756,1736,6460]
    grid = {(r["shape"],r["variant"],int(r["seed"]),r["case"]): r for r in rows}
    for shape, job in m.jobs.items():
        for seed in m.model.seeds:
            for label, _, ranks, _, _, start, stop, _, _ in m.model.layouts:
                for group in m.model.groups:
                    r = grid[shape,group,seed,label]
                    assert [int(r[k]) for k in ("job","ranks","first","last")] == [job,ranks,start,stop]
                    other = grid["box",group,seed,label]
                    assert all(r[k] == other[k] for k in fields+["changes_sha256","counts_sha256","observations_sha256"])
                    shared = grid[shape,"shared",seed,label]
                    assert all(r[k] == shared[k] for k in fields+["frames_sha256","changes_sha256","counts_sha256"])
    with zipfile.ZipFile(m.here/"rank-files.zip") as archive:
        assert len(archive.namelist()) == len(set(archive.namelist())) == 10704
        if arg:
            root = zipfile.Path(archive)
            assert m.replay(root) == table.read_text()
            distances(root,rows)
            print("Reconstructed all 6832 rank files from the archive")
    if arg and arg!="--packed":
        assert m.replay(Path(arg).resolve()) == table.read_text()
        print("Reconstructed live files")
    print("256 catalytic segments, 2992 frames, 768 free and 204 release-coupled changes")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [--packed | PBS_ROOT]")
    check(sys.argv[1] if len(sys.argv)>1 else None)
