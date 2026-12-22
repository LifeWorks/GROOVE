"""Rebuild both rank grids from standalone merged trajectories and rank records."""
import csv
from io import StringIO
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
import domain_catalytic as model

solver = "59ecc369003abc0f2a907ec321ad5c788426f3d7"
driver = "4aab26a886136029242df7a5e4edbacedfcd4e6f"
jobs = {"box": 318900, "sphere": 318901}


def distances(root, rows, sources):
    error = 0.
    for r in rows:
        if r["shape"] != "box":
            continue
        frames = []
        for job in sources.values():
            path = root/f"{job}.bcm11"/r["variant"]/r["seed"]/r["case"]
            table, _ = model.base.frames(path, None, int(r["ranks"]), int(r["first"]), int(r["last"]))
            frames.append(table)
        assert frames[0].keys() == frames[1].keys()
        for step, points in frames[0].items():
            assert points.keys() == frames[1][step].keys()
            for i, (kind, state, xyz, partner) in points.items():
                k, s, p, mate = frames[1][step][i]
                assert (k, s, mate)==(kind, state, partner)
                error = max(error, max(abs(x-y) for x, y in zip(xyz,p)))
    print("Maximum absolute coordinate difference across shapes in nm", error)
    assert error < 1e-10


def files(folder, rows, record):
    yield from ("job.log", "manifest.sha256", record+".tsv")
    for name in sorted((folder/"input").iterdir()):
        yield "input/"+name.name
    for r in rows:
        rel = f'{r["variant"]}/{r["seed"]}/{r["case"]}/'
        for name in ("merged.tsv", "counts.dat", "observables.dat", "changes.dat"):
            yield rel+name
        first, last, n = [int(r[k]) for k in ("first", "last", "ranks")]
        if record == "removal_rates":
            for rank in range(n):
                yield rel+f"events-{rank}.tsv"
        for step in range(min(first+1, last), last+1):
            prefix = rel+f"restart-{step}/"
            yield prefix+"manifest"
            for i in range(n):
                yield prefix+f"rank-{i}.bin"


def replay(root, archive=None, *, runner=model, sources=jobs, origin=driver, record="catalytic"):
    result = StringIO()
    out = csv.writer(result, delimiter="\t", lineterminator="\n")
    for shape, job in sources.items():
        folder = root/f"{job}.bcm11"
        log = (folder/"job.log").read_text().splitlines()
        assert log[:2] == ["Testing "+solver, "Driver "+origin] and log[-1] == "exit=0"
        assert (log[2]=="Spherical population domain_"+record) == (shape=="sphere")
        raw = StringIO()
        runner.check(folder, None, raw)
        assert raw.getvalue() == (folder/(record+".tsv")).read_text()
        rows = list(csv.DictReader(raw.getvalue().splitlines(), delimiter="\t"))
        assert len(rows) == 128
        if archive:
            for name in files(folder, rows, record):
                archive.writestr(ZipInfo(f"{job}.bcm11/{name}"), (folder/name).read_bytes(),
                                 compress_type=ZIP_DEFLATED)
        if shape == "box":
            out.writerow(["job","shape",*rows[0]])
        for r in rows:
            out.writerow([job, shape, *r.values()])
    return result.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    dest = Path(sys.argv[2])
    with ZipFile(dest/"rank-files.zip","w") as archive:
        (dest/"rates.tsv").write_text(replay(Path(sys.argv[1]), archive))
    print("Saved", len(archive.namelist()), "files")
