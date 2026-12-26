"""Exercise both historical shell entry points on current serial text cuts."""
import csv
import os
from pathlib import Path
import shutil
from transfer_site import root, run, cpp, rust

os.environ["NERDSS_DATA"] = str(rust.parent / "nerdss-data")
helpers = Path("helper_scripts").resolve()
fixtures = Path("rust/tests/fixtures").resolve()


def series(directory):
    with (directory / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    if len(rows) > 1 and rows[-1] == rows[-2]:
        rows.pop()
    return header, rows


def check(name, tag, expected, cut, table):
    here = root / name
    here.mkdir()
    path = fixtures / name
    source = path / (tag + ".txt")
    stream = path / (tag + ".bin")
    shutil.copy(source, here / "restart.dat")
    outputs = []
    for wrapper in ("inp", "puc"):
        rc = run(here, wrapper, [helpers / f"gen_delete_{wrapper}.bsh", "A:U", wrapper + "_files"])
        table.writerow([name, wrapper, rc, "-", "-", "-", "-", "-"])
        assert not rc
        dest = here / (wrapper + "_files")
        outputs.append({p.name: p.read_bytes() for p in dest.iterdir()})
    assert outputs[0] == outputs[1]
    assert source.read_bytes() == (here / "restart.dat").read_bytes()
    dest = here / "inp_files"
    text = dest / "new_restart.inp"
    assert len((dest / "Original_ReducedMolecule.dat").read_text().splitlines()) == expected
    stock = here / "stock"
    stock.mkdir()
    shutil.copy(text, stock / "restart.dat")
    shutil.copy(stream, stock / "rng_state")
    status = run(stock, "cpp", [cpp, "-r", "restart.dat", "-s", "123"])
    table.writerow([name, "original", status, "-", "-", "-", "-", "-"])
    ok = not status
    for mode, args in [
        ("complete", ["-r", text, "--cpp-rng", stream]),
        ("first", ["-r", text, "--cpp-rng", stream, "--until", str(cut + 2)]),
        ("native", ["--cpp-model", text, "-r", "first/restart.rsdat"]),
    ]:
        rc = run(here, mode, [rust, *args, "--export-cpp", "--out", mode])
        target = here / mode
        results = ["-"] * 5
        if not rc and not status and mode != "first":
            original = stock / "DATA"
            header, timeline = series(original)
            cols, rows = series(target)
            points = (original / "final_coords.xyz").read_bytes().splitlines()
            last = (target / "final_coords.xyz").read_bytes().splitlines()
            results = list(map(int, [
                cols == header,
                rows == timeline[2 if mode == "native" else 0:] and len(timeline) == 11-cut,
                points[:2] == last[:2],
                points[2:] == last[2:],
                (original / "rng_state").read_bytes() == (target / "rng_state").read_bytes()
            ]))
            ok &= all(results)
        table.writerow([name, mode, rc, *results])
        ok &= not rc
    if (here / "native/restart.rsdat").exists():
        ok &= (here / "complete/restart.rsdat").read_bytes() == (here / "native/restart.rsdat").read_bytes()
    table.writerow([name, "all", int(not ok), "-", "-", "-", "-", "-"])
    return ok


with (root / "continuation.tsv").open("w", buffering=1) as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow("case route exit header timeline xyz_header sites rng".split())
    assert all([check("flat_free", "states-5", 3, 5, table),
                check("labeled_pair", "bound", 2, 1, table)])
