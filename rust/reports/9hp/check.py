"""Verify the removal grid and optionally replay all archived shards."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
import zipfile
import measure as m


def check(arg):
    table = m.here/"rates.tsv"
    assert (m.here/"tables.sha256").read_text() == "".join(
        sha256((m.here/name).read_bytes()).hexdigest()+"  "+name+"\n" for name in ("rates.tsv","rank-files.zip"))
    with table.open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    assert len(rows) == 256
    assert sum(int(r["last"])-int(r["first"])+1 for r in rows) == 2992
    assert sum(max(1,int(r["last"])-int(r["first"]))*int(r["ranks"]) for r in rows) == 6832
    fields = "free lower upper restored bonds breaks cross unsampled shards history negative".split()
    assert [sum(int(r[k]) for r in rows) for k in fields] == [192,264,236,0,1336,1764,180,0,6832,192,3096]
    # A shared observable starts at zero, a separate one at the original
    # free count. Check each independently while comparing physical events.
    for name, count in (("mixed", 1234), ("shared", 1862)):
        assert sum(int(r["negative"]) for r in rows if r["variant"] == name) == count
    common = [k for k in fields if k != "negative"]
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
                    assert all(r[k] == shared[k] for k in common+["frames_sha256","changes_sha256","counts_sha256"])
    with zipfile.ZipFile(m.here/"rank-files.zip") as archive:
        assert len(archive.namelist()) == len(set(archive.namelist())) == 11326
        assert sum('/events-' in name for name in archive.namelist()) == 624
        if arg:
            root = zipfile.Path(archive)
            assert m.replay(root) == table.read_text()
            m.archive.distances(root, rows, m.jobs)
            print("Reconstructed all 6832 rank files from the archive")
    if arg and arg!="--packed":
        assert m.replay(Path(arg).resolve()) == table.read_text()
        print("Reconstructed live files")
    print("256 removal segments, 2992 frames, 192 free and 500 release-coupled removals")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [--packed | PBS_ROOT]")
    check(sys.argv[1] if len(sys.argv)>1 else None)
