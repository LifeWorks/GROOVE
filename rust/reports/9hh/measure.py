"""Recheck the edited compartment grids and replay the four changed native histories."""
import csv
import importlib.util
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("original", here.parent / "9hf/measure.py")
original = importlib.util.module_from_spec(spec)
spec.loader.exec_module(original)
jobs = {"transfer": 318840, "pair": 318836}
revision = "3bb953ac281d9c388709046b3db796500ab0fd4e"


def cpp_pose(path):
    lines = iter(path.read_text().splitlines())
    next(s for s in lines if s.startswith("#All Molecules"))
    assert next(lines).split() == ["2", "2"]
    coords = []
    for particle in range(2):
        assert int(next(lines).split()[0]) == particle
        next(lines)
        coords.extend(map(float, next(lines).split()))
        for _ in range(3):
            next(lines)
        assert int(next(lines)) == 7
        for site in range(7):
            fields = next(lines).split()
            assert int(fields[1]) == site
            coords.extend(map(float, next(lines).split()))
            if fields[-1] == "1":
                next(lines)
        for _ in range(6):
            next(lines)
    assert len(coords) == 48
    return coords


def native_pose(base, name, step):
    directory = base / name
    with tempfile.TemporaryDirectory() as output:
        result = Path(output) / "run"
        cmd = [base / "cargo/debug/nerdss-rs", "-f", "model.inp", "-a", "first", "-a", "second",
               "-r", "edited/restart.rsdat", "--out", result, "--until", str(step)]
        subprocess.run(cmd, cwd=directory, check=True, timeout=45, capture_output=True)
        state = result / "restart.rsdat"
        snap = original.sha(state)
        if step == 10:
            assert snap == original.sha(directory / "full/restart.rsdat")
        lines = state.read_text().splitlines()
        assert int(lines[1].split()[1]) == step
        coords = []
        for i in range(2):
            row = lines[3+i].split()
            assert len(row) == 33 and row[:2] == [str(i), "1"]
            center = list(map(float, row[2:5]))
            coords.extend(center)
            coords.extend(center[j % 3]+float(x) for j, x in enumerate(row[5:26]))
        assert len(coords) == 48
        return snap, coords


def trace(writer, before, after, name, bonds):
    for step in range(2, 11):
        rel = Path(name) / f"back/RESTARTS/restart{step}.dat"
        cpp = cpp_pose(after / rel)
        assert cpp == cpp_pose(before / rel)
        old, a = native_pose(before, name, step)
        new, b = native_pose(after, name, step)
        def maximum(values):
            return max(abs(x-y) for x, y in zip(cpp, values))
        # Flat positions 0 and 24 are centers. Position 33 is x at particle 1, site 2.
        writer.writerow([name, step, bonds[step-2:step], old, new, maximum(a), maximum(b),
                         *[p[i] for i in (0, 24, 33) for p in (cpp, a, b)]])


def tables(root):
    grids = StringIO()
    traces = StringIO()
    rates, probe = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (grids, traces)]
    probe.writerow(("name step transition old_snapshot new_snapshot old_max_nm new_max_nm "
                    "cpp0 old0 new0 cpp1 old1 new1 cpp_site old_site new_site").split())
    for kind, job in jobs.items():
        current = root / f"{job}.bcm11"
        before = root / f"{original.jobs[kind]}.bcm11"
        log = (current / "job.log").read_text().splitlines()
        assert log[0] == "Testing "+revision and log[-1] == "exit=0"
        rows = original.read(current / "compartment_rates.tsv")
        previous = original.read(before / "compartment_rates.tsv")
        assert len(previous) == len(rows) == (48 if kind == "pair" else 120)
        for old, row in zip(previous, rows):
            if not grids.tell():
                rates.writerow(["job", "kind", *row, "inward", "outward", "frames",
                                "max_error_nm", "differences", "trajectory_sha256"])
            assert all(old[k] == row[k] for k in row if k not in ("sha256", "back_xyz"))
            name = "-".join(row[k] for k in ("shape", "case", "seed"))
            rates.writerow([job, kind, *row.values(), *original.sample(current / name, row)])
            if old["sha256"] != row["sha256"]:
                assert kind == "pair"
                trace(probe, before, current, name, row["states"])
    return {"rates": grids.getvalue(), "motion": traces.getvalue()}


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    for key, table in tables(Path(sys.argv[1]).resolve()).items():
        (Path(sys.argv[2]) / f"{key}.tsv").write_text(table)
