"""Original independent rigid poses with a population declaration and no binding."""
import csv
import os
from pathlib import Path
import shutil
from transfer_site import root, run, cpp, rust


def counts(path):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    if rows[-1] == rows[-2]:
        rows.pop()
    return header, rows


def exercise(name, table):
    folder = "birth" if name == "source" else name
    d = root / folder
    d.mkdir()
    fixtures = Path("rust/tests/fixtures/rigid")
    for kind in ("A", "B"):
        shutil.copy(fixtures / (kind + ".mol"), d)
    text = (fixtures / "short.inp").read_text().replace("RNGwrite = true", "RNGwrite = 1")
    declaration = {
        "sink": "B(z) -> NULL\n    rate = 1e9",
        "source": "NULL -> B(z)\n    onRate3Dka = 0.4",
        "whole": "A(x,y) -> NULL\n    rate = 1e9",
    }[name]
    (d / "model.inp").write_text(text.replace("end reactions", "    " + declaration + "\nend reactions"))
    args = ["-f", "model.inp", "-s", "123"]
    source = os.environ.get("SINK_JOB" if name == "sink" else "STOCK_JOB")
    ref = d
    if source:
        ref = root.parent / (source + ".bcm11") / folder
        for f in d.iterdir():
            assert f.read_bytes() == (ref / f.name).read_bytes()
    else:
        rc = run(d, "cpp", [cpp, *args])
        if rc or not (ref / "RESTARTS/restart1.dat").is_file():
            table.writerow([name, "cpp", rc] + ["-"] * 5)
            return False
    orig = ref / "DATA"
    header, rows = counts(orig)
    assert len(rows) == 11
    checks = []

    def verify(mode, k, rc, path):
        if rc:
            table.writerow([name, mode, rc] + ["-"] * 5)
            log = d / (mode + ".log") if mode != "back" else path.parent / "cpp.log"
            print(name, mode, rc, log.read_text().splitlines()[-1:])
            checks.append(False)
            return
        cols, got = counts(path)
        a = (orig / "final_coords.xyz").read_bytes().splitlines()
        b = (path / "final_coords.xyz").read_bytes().splitlines()
        stream = (orig / "rng_state").read_bytes() == (path / "rng_state").read_bytes()
        values = [cols == header, got == rows[k:], a[:2] == b[:2], a[2:] == b[2:], stream]
        table.writerow([name, mode, rc, *map(int, values)])
        checks.append(all(values))

    def attempt(mode, args, k):
        rc = run(d, mode, [rust, *args, "--out", mode])
        verify(mode, k, rc, d / mode)
        return rc

    attempt("native", args, 0)
    failed = attempt("export", [*args, "--export-cpp"], 0)
    for mode, src in (("stock", ref), ("tagged", d / "export")):
        if failed and mode == "tagged":
            continue
        cut = src / "RESTARTS"
        attempt(mode, ["-f", "model.inp", "--import-cpp", cut / "restart1.dat",
                       "--cpp-rng", cut / "rng_state1", "--export-cpp"], 1)
    if not failed:
        back = d / "back"
        back.mkdir()
        shutil.copy(cut / "restart1.dat", back / "restart.dat")
        shutil.copy(cut / "rng_state1", back / "rng_state")
        rc = run(back, "cpp", [cpp, "-r", "restart.dat", "-s", "123"])
        verify("back", 1, rc, back / "DATA")
    return all(checks)


with (root / "bodies.tsv").open("w", buffering=1) as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow(["case", "mode", "exit", "columns", "counts", "xyz_header", "particles", "rng"])
    cases = os.environ.get("CASES", "sink.source.whole").split(".")
    assert all([exercise(name, table) for name in cases])
