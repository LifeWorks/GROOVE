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
def records(path):
    data = path.read_bytes()
    if path.name.startswith("transition_"):
        assert data.startswith(b"time: ")
        head, rows = b"", data.split(b"time: ")[1:]
    else:
        head, *rows = data.splitlines()
    if len(rows) > 1 and rows[-1] == rows[-2]:
        rows.pop()
    return head, rows


def same(f, a, b, step):
    x, y = a/f, b/f
    if not x.is_file() or not y.is_file():
        return "-"
    if f not in fields[3:]:
        return int(x.read_bytes() == y.read_bytes())
    head, baseline = records(x)
    label, rows = records(y)
    count = 10 - step + int(f != "observables_time.dat")
    return int(head == label and len(rows) == count and baseline[-count:] == rows)


def compare(name, k, status, folder):
    row = [same(f, case/"native", folder, k) for f in fields]
    row[2] = same("rng_state", case/"export", folder, k)
    row.append(same("rng_state", original/"DATA", folder, k))
    writer.writerow([name, k, status, *row])
    checks.append(row[1:] if name in ("return", "original") else row)


checks = []
with (root / "cuts.tsv").open("w") as out:
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow(["input", "step", "exit", *fields, "cpp_stream"])
    compare("original", 0, 0, original/"DATA")
    compare("fresh", 0, history[1][1], case/"export")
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
            compare(name, k, status, case/tag)
        if (case / "export").joinpath("RESTARTS", f"restart{k}.dat").is_file():
            reference = root / f"back{k}"
            reference.mkdir()
            for f, ext in [("restart", ".dat"), ("rng_state", "")]:
                shutil.copy(case/"export/RESTARTS"/f"{f}{k}{ext}", reference/(f+ext))
            status = run(reference, "cpp", [cpp, "-r", "restart.dat", "-s", "1"])
            history.append((reference.name, status, []))
            compare("return", k, status, reference/"DATA")
assert all(not status for _, status, _ in history), history
assert len(checks) == 8 and all(all(v == 1 for v in row) for row in checks), checks
