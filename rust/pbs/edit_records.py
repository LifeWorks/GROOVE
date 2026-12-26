"""Two point writer branches with an edit before a forward record (#537, #538)."""
import csv
import os
from pathlib import Path
import shutil
from transfer_site import root, run, rust, cpp

fixture = Path("rust/tests/fixtures/gui/state")
cases = [
    ("coupled", "NULL -> B(s~P)", 5, 123),
    ("convert", "A(s) -> NULL", 1000000, 3),
]
fields = ["final_coords.xyz", "rng_state", "copy_numbers_time.dat",
          "transition_matrix_time.dat", "observables_time.dat", "restart.rsdat"]


def prepare(name, reaction, rate):
    folder = root / name
    folder.mkdir()
    for f in ("contact.txt", "A.mol", "B.mol"):
        shutil.copy(fixture / f, folder)
    text = (fixture / (name + ".inp")).read_text()
    text = text.replace("A : 12", "A : 1").replace("B : 4", "B : 1")
    text = text.replace("checkPoint = 100", "checkPoint = 1\n    RNGwrite = 1")
    text = text.replace("start reactions", f"start reactions\n    {reaction}\n    rate = {rate}\n    observeLabel = edit\n")
    if name == "convert":
        text = text.replace("end reactions", "    observeLabel = switched\nend reactions")
    (folder / "model.inp").write_text(text)
    return folder


def compare(before, after, f):
    if not (before/f).is_file() or not (after/f).is_file():
        return "-"
    first, last = ((d/f).read_bytes() for d in (before, after))
    if not f.endswith(".dat"):
        return int(first == last)
    if f.startswith("transition"):
        return int(first.split(b"time: ")[-1] == last.split(b"time: ")[-1])
    return int(first.splitlines()[-1] == last.splitlines()[-1])


def execute(table, name, reaction, rate, seed):
    d = prepare(name, reaction, rate)
    args = ["-f", "model.inp", "-s", str(seed), "-c", "contact.txt"]
    source = os.environ.get("STOCK_JOB")
    if source:
        old = root.parent / (source + ".bcm11") / name
        for f in d.iterdir():
            assert f.read_bytes() == (old/f.name).read_bytes()
    else:
        old = d
        assert run(d, "cpp", [cpp, *args]) == 0
    assert (old/"DATA/restart.dat").is_file()
    reference = old/"DATA"
    def take(tag, cmd, base):
        code = run(d, tag, [rust, *cmd, "--out", tag, "--serial-neighbors"])
        print(name, tag, code, (d/(tag+".log")).read_text().splitlines()[-1:])
        row = [compare(base, d/tag, f) for f in fields]
        table.writerow([name, tag, code, *row])
        return code, row
    assert take("native", args, reference)[0] == 0
    ok, row = take("export", [*args, "--export-cpp"], d/"native")
    checks = [(ok, row)]
    for k in (1, 5):
        for tag, folder in [("stock", old), ("tagged", d/"export")]:
            if tag == "tagged" and ok:
                continue
            data = folder/"RESTARTS"
            cut, state = data/f"restart{k}.dat", data/f"rng_state{k}"
            assert cut.is_file() and state.is_file()
            status, result = take(tag+str(k), ["-f", "model.inp", "--import-cpp", cut,
                                               "--cpp-rng", state, "--export-cpp"],
                                  reference if tag == "stock" else d/"native")
            checks.append((status, result[:-1] if tag == "stock" else result))
        if ok == 0:
            folder = d/f"back{k}"
            folder.mkdir()
            shutil.copy(cut, folder/"restart.dat")
            shutil.copy(state, folder/"rng_state")
            status = run(folder, "cpp", [cpp, "-r", "restart.dat", "-s", str(seed)])
            table.writerow([name, f"back{k}", status, *[compare(d/"native", folder/"DATA", f) for f in fields]])
            assert status == 0
    return checks


with (root / "edits.tsv").open("w") as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow(["model", "path", "exit", *fields])
    results = [execute(table, *case) for case in cases]
assert all(not code and all(v == 1 for v in row) for group in results for code, row in group), results
