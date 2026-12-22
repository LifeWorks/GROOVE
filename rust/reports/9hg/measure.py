"""Reconstruct all six execution layouts from their original output files."""
import csv
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "pbs"))
from point_workers import fingerprint, layouts, restart, signature

revision = "a93e77343f0f847f53c796c02ddfa7c66a1caa6e"
jobs = {"turnover": 318582, "pair": 318583, "transfer": 318584}
physical = ("rng_state", "final_coords.xyz", "trajectory.xyz",
            "copy_numbers_time.dat", "observables_time.dat")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def plan(start, cut, between=False):
    yield "parent", "serial", "-", start, 0
    yield "origin", "mpi", "parent", start, 0
    for i, engine in enumerate(("rayon", "local")):
        if between and i == 1:
            yield "middle", "serial", "-", cut, 1
            yield "between", "hybrid", "middle", cut, 1
        step = start if between and i == 0 else cut
        yield f"edit{i}", "serial", "-", step, i+1
        yield f"stage{i}", engine, f"edit{i}", step, i+1
    yield "direct", "serial", "-", 10, 2
    for engine in ("rayon", "mpi", "local", "hybrid"):
        yield "full_"+engine, engine, "direct", 10, 2
    yield "later", "serial", "-", 5, 2
    yield "cut", "hybrid", "later", 5, 2
    yield "tail", "serial", "-", 10, 2
    for engine in ("local", "threaded"):
        yield "tail_"+engine, engine, "tail", 10, 2
    yield "imported", "serial", "-", 10, 2
    yield "return", "hybrid", "imported", 10, 2


def build(root, sources=jobs, solver=revision, driver=revision, prefix="rigid_rates_"):
    text = StringIO()
    out = csv.writer(text, delimiter="\t", lineterminator="\n")
    out.writerow(("job group shape variant seed schedule part engine ranks threads local step changes "
                  "reference files full_sha256 restart_sha256 physical_sha256 version").split())
    for group, job in sources.items():
        base = root / f"{job}.bcm11"
        log = (base / "job.log").read_text().splitlines()
        assert log[:3] == ["Testing "+solver, "Driver "+driver, "Set "+prefix+group]
        assert log[-1] == "exit=0"
        for row in read(base / "rate_workers.tsv"):
            key = [row[k] for k in ("shape", "variant", "seed", "schedule")]
            folder = base / "-".join(key) / row["part"]
            files = fingerprint(folder)
            assert len(files) == int(row["files"])
            assert signature(files) == row["full_sha256"]
            assert files[restart] == row["restart_sha256"]
            with (folder / restart).open() as f:
                version = f.readline().split()[1]
                if version == "44":
                    version = f.readline().split()[1]
            fields = [row[k] for k in ("part", "engine", "ranks", "threads", "local", "step",
                                       "changes", "reference", "files", "full_sha256", "restart_sha256")]
            outputs = {k: files[k] for k in physical if k in files}
            if row["part"] in ("direct", "imported"):
                assert len(outputs) == len(physical)
            out.writerow([job, group, *key, *fields, signature(outputs), version])
    return text.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    (Path(sys.argv[2]) / "segments.tsv").write_text(build(Path(sys.argv[1])))
