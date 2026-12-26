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

review = os.environ.get("REVIEW_JOB")
if review:
    results = root.parent / (review + ".bcm11")
    with (results / "cuts.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
        assert len(rows) == 8 and all(row["exit"] == "0" for row in rows)
    for f in case.iterdir():
        assert f.read_bytes() == (results / "case" / f.name).read_bytes()
    case = results / "case"
else:
    results = root

history = []
def attempt(name, params):
    status = 0 if review else run(case, name, [rust, *params, "--serial-neighbors", "--out", name])
    history.append((name, status, (case / (name + ".log")).read_text().splitlines()[-1:]))
    print(history[-1])
    return status

assert attempt("native", args) == 0
attempt("export", args + ["--export-cpp"])
fields = ["restart.rsdat", "final_coords.xyz", "rng_state", "transition_matrix_time.dat",
          "copy_numbers_time.dat", "observables_time.dat"]
def records(path, origin):
    data = path.read_bytes()
    if path.name.startswith("transition_"):
        assert data.startswith(b"time: ")
        head, rows = b"", data.split(b"time: ")[1:]
    elif path.name == "observables_time.dat" and origin == "return":
        head, rows = b"", data.splitlines()
    else:
        head, *rows = data.splitlines()
    if origin in ("return", "original"):
        assert rows[-1] == rows[-2], (path, rows[-2:])
        rows.pop()
    return head, rows


def same(f, a, b, step, origin):
    x, y = a/f, b/f
    if not x.is_file() or not y.is_file():
        return "-"
    if f not in fields[3:]:
        return int(x.read_bytes() == y.read_bytes())
    head, baseline = records(x, "native")
    label, rows = records(y, origin)
    # Observables start at 1 on a fresh run. On restart C++ appends
    # observables and transition blocks after the cut, including every
    # numerical observable row without a new header (#536).
    first = step
    if f == "observables_time.dat":
        first = max(1, step)
        if origin == "return":
            first, head = step + 1, b""
    elif f == "transition_matrix_time.dat" and origin == "return":
        first = step + 1
    count = 11 - first
    return int(head == label and len(rows) == count and baseline[-count:] == rows)


def compare(name, k, status, folder):
    row = [same(f, case/"native", folder, k, name) for f in fields]
    row.append(same("rng_state", original/"DATA", folder, k, name))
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
            reference = results / f"back{k}"
            status = 0
            if not review:
                reference.mkdir()
                for f, ext in [("restart", ".dat"), ("rng_state", "")]:
                    shutil.copy(case/"export/RESTARTS"/f"{f}{k}{ext}", reference/(f+ext))
                status = run(reference, "cpp", [cpp, "-r", "restart.dat", "-s", "1"])
            history.append((reference.name, status, []))
            compare("return", k, status, reference/"DATA")
assert all(not status for _, status, _ in history), history
assert len(checks) == 8 and all(all(v == 1 for v in row) for row in checks), checks
