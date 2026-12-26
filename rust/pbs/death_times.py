"""Compare a single archived deletion with component transition recording (#535)."""
import csv
import os
from pathlib import Path
import shutil
from transfer_site import root, run, rust, cpp

fixture = Path("rust/tests/fixtures/point_types/removed")
case = root / "case"
case.mkdir()
for mol in fixture.glob("*.mol"):
    (case / mol.name).write_text(mol.read_text() + "\ncountTransition=true\ntransitionMatrixSize=4\n")
for f in ("model.inp", "coords"):
    shutil.copy(fixture / f, case)
args = ["-f", "model.inp", "-s", "1", "-c", "coords"]
source = os.environ.get("STOCK_JOB")
if source:
    original = root.parent / (source + ".bcm11") / "case"
    for f in case.iterdir():
        assert f.read_bytes() == (original / f.name).read_bytes()
else:
    original = case
    assert run(case, "cpp", [cpp, *args]) == 0
    assert (case / "RESTARTS/restart1.dat").is_file()

history = []
def attempt(name, params):
    status = run(case, name, [rust, *params, "--serial-neighbors", "--out", name])
    history.append((name, status, (case / (name + ".log")).read_text().splitlines()[-1:]))
    print(history[-1])
    return status

assert attempt("native", args) == 0
attempt("export", args + ["--export-cpp"])
fields = ["restart.rsdat", "final_coords.xyz", "rng_state", "transition_matrix_time.dat",
          "copy_numbers_time.dat", "observables_time.dat"]
def same(f, a, b):
    x, y = a/f, b/f
    return int(x.read_bytes() == y.read_bytes()) if x.is_file() and y.is_file() else "-"

with (root / "cuts.tsv").open("w") as out:
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow(["input", "step", "exit", *fields, "cpp_stream"])
    for k in [1, 5]:
        for name, folder in [("stock", original), ("tagged", case/"export")]:
            cuts = folder / "RESTARTS"
            archive, stream = cuts/f"restart{k}.dat", cuts/f"rng_state{k}"
            if not archive.is_file():
                assert name == "tagged" and history[1][1]
                continue
            assert stream.is_file()
            tag = f"{name}{k}"
            status = attempt(tag, ["-f", "model.inp", "--import-cpp", archive,
                                   "--cpp-rng", stream, "--export-cpp"])
            run_path = case / tag
            writer.writerow([name, k, status,
                             *[same(f, case/"native", run_path) for f in fields],
                             same("rng_state", original, run_path)])
        if (case / "export").joinpath("RESTARTS", f"restart{k}.dat").is_file():
            reference = root / f"back{k}"
            reference.mkdir()
            for f, ext in [("restart", ".dat"), ("rng_state", "")]:
                shutil.copy(case/"export/RESTARTS"/f"{f}{k}{ext}", reference/(f+ext))
            status = run(reference, "cpp", [cpp, "-r", "restart.dat", "-s", "1"])
            history.append((reference.name, status, []))
            writer.writerow(["return", k, status,
                             *[same(f, reference/"DATA", case/f"tagged{k}") for f in fields],
                             same("rng_state", reference, case/f"tagged{k}")])
assert all(not status for _, status, _ in history), history
