"""Replay ordered distributed birth and removal rates, including the original rank files."""
import csv
from io import StringIO
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "pbs"))
import domain_rates as rates

revision = "24b198b7c511a5b072802cc7c80bf42ccaa74e0e"
driver = "c049f6aabe0b2ff8a298477b64ff4d5a04906a5a"
jobs = {(shape, mode): 318880+i for i, (shape, mode) in enumerate(
    (("box", "bound"), ("box", "free"), ("sphere", "bound"), ("sphere", "free")))}
seeds = (1, 17, 832, 5, 2, 7, 123, 19)


def inventory(directory, rows):
    yield from ("job.log", "rates.tsv", "manifest.sha256")
    for name in sorted((directory/"input").iterdir()):
        yield "input/"+name.name
    for r in rows:
        base = f'dynamic/{r["seed"]}/{r["case"]}/'
        for name in ("merged.tsv", "changes.dat", "observables.dat", "counts.dat"):
            yield base+name
        first, last = (int(r[k]) for k in ("first", "last"))
        for step in range(min(first+1, last), last+1):
            prefix = base+f"restart-{step}/"
            yield prefix+"manifest"
            for rank in range(int(r["ranks"])):
                yield prefix+f"rank-{rank}.bin"


def compare(a, b):
    assert a.keys() == b.keys()
    error = 0.
    for step, (first, limit, _, prior) in a.items():
        second, other, _, stage = b[step]
        assert limit == other and prior == stage and first.keys() == second.keys()
        for i, (kind, state, xyz, mate) in first.items():
            k, s, position, partner = second[i]
            assert (k, s, partner) == (kind, state, mate)
            error = max(error, max(abs(x-y) for x, y in zip(xyz, position)))
    return error


def replay(root, archive=None):
    raw = StringIO()
    output = csv.writer(raw, delimiter="\t", lineterminator="\n")
    box = {}
    for (shape, mode), job in jobs.items():
        folder = root/f"{job}.bcm11"
        log = (folder/"job.log").read_text().splitlines()
        assert log[:3] == ["Testing "+revision, "Driver "+driver, "Parent rates "+mode]
        assert log[-1] == "exit=0"
        assert (log[3] == "Spherical population domain_rates") == (shape=="sphere")
        recorded = list(csv.DictReader((folder/"rates.tsv").read_text().splitlines(), delimiter="\t"))
        assert len(recorded) == len(seeds)*len(rates.layouts)
        if archive:
            for rel in inventory(folder, recorded):
                info = ZipInfo(f"{job}.bcm11/{rel}")
                archive.writestr(info, (folder/rel).read_bytes(), compress_type=ZIP_DEFLATED)
        if job == 318880:
            output.writerow(["job", "shape", "parent", *recorded[0], "position_error_nm"])
        ids = {}
        expected = iter(recorded)
        for seed in seeds:
            traces = {}
            for layout in rates.layouts:
                row = next(expected)
                actual = rates.inspect(folder/"dynamic"/str(seed), None, "dynamic", seed, layout, traces, ids, mode)
                assert list(map(str, actual)) == list(row.values()), (job, seed, layout[0])
                key = mode, seed, layout[0]
                trace = traces[layout[0]]
                error = "-"
                if shape == "box":
                    box[key] = trace
                else:
                    error = compare(box.pop(key), trace)
                output.writerow([job, shape, mode, *actual, error])
            for left, right in rates.peers.items():
                for step, item in traces[left].items():
                    assert item[:3] == traces[right][step][:3]
    assert not box
    return raw.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    folder = Path(sys.argv[2])
    with ZipFile(folder/"rank-files.zip", "w") as archive:
        (folder/"rates.tsv").write_text(replay(Path(sys.argv[1]), archive))
    print("Saved", len(archive.namelist()), "files")
