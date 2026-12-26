"""Repeat a serial export after the two point sinks exhaust all live slots."""
import csv
import os
from decimal import Decimal
from pathlib import Path
import shutil
from transfer_site import root, run, rust, cpp

fixture = Path("rust/tests/fixtures/point_types/removed")
d = root / "case"
d.mkdir()
for kind in ("B", "R"):
    shutil.copy(fixture / (kind + ".mol"), d)
head = (fixture / "model.inp").read_text().split("start molecules")[0]
(d / "model.inp").write_text(head + """start molecules
    B : 1
    R : 1
end molecules
start reactions
    B(x) -> NULL
    rate = 1e9
    R(x) -> NULL
    rate = 1e9
    B(x) + R(x) <-> B(x!1).R(x!1)
    onRate3Dka = 1e8
    offRatekb = 1e6
    sigma = 1
    norm1 = [0,0,1]
    norm2 = [0,0,1]
    assocAngles = [nan,nan,nan,nan,nan]
end reactions
""")
coords = (fixture / "coords").read_text().splitlines()
(d / "coords").write_text(coords[0] + "\n" + coords[2].replace(" 3 ", " 2 ") + "\n")
args = ["-f", "model.inp", "-s", "1", "-c", "coords"]
source = os.environ.get("STOCK_JOB")
original = d
if source:
    original = root.parent / (source + ".bcm11") / "case"
    for f in d.iterdir():
        assert f.read_bytes() == (original / f.name).read_bytes()
else:
    assert run(d, "cpp", [cpp, *args]) == 0


def rows(path):
    with (path / "copy_numbers_time.dat").open() as inp:
        hdr, *data = csv.reader(inp)
    if data[-1] == data[-2]:
        data.pop()
    return hdr, data


hdr, data = rows(original / "DATA")
assert [Decimal(row[0]) for row in data] == [Decimal(k) / 1000000 for k in range(11)]
assert data[0][1:] == ["1", "1", "0"]
assert all(row[1:] == ["0", "0", "0"] for row in data[1:])
passes = []
with (root / "empty.tsv").open("w") as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow(["mode", "cut", "exit", "counts", "pose", "rng", "native", "text"])

    def attempt(name, params, k, export):
        flags = ["--export-cpp"] if export else []
        rc = run(d, name, [rust, *params, *flags, "--serial-neighbors", "--out", name])
        if rc:
            print(name, rc, (d / (name + ".log")).read_text().splitlines()[-1:])
            table.writerow([name, k, rc] + ["-"] * 5)
            passes.append(False)
            return
        result = d / name
        reference = original / "DATA"
        checks = [rows(result) == (hdr, data[k:]),
                  (result / "final_coords.xyz").read_bytes() == (reference / "final_coords.xyz").read_bytes(),
                  (result / "rng_state").read_bytes() == (reference / "rng_state").read_bytes(),
                  (result / "restart.rsdat").read_bytes() == (d / "full/restart.rsdat").read_bytes(),
                  not export or (result / "restart.dat").read_bytes() == (d / "full/restart.dat").read_bytes()]
        table.writerow([name, k, rc] + [int(i) for i in checks])
        passes.append(all(checks))

    attempt("full", args, 0, True)
    for label, src in (("original", original), ("tagged", d / "full")):
        cut = src / "RESTARTS"
        opts = ["-f", "model.inp", "--import-cpp", cut / "restart1.dat", "--cpp-rng", cut / "rng_state1"]
        for export in (False, True):
            attempt(label + ("_export" if export else "_native"), opts, 1, export)
    back = d / "back"
    back.mkdir()
    for name, suffix in [("restart", ".dat"), ("rng_state", "")]:
        shutil.copy(d / "full/RESTARTS" / (name + "1" + suffix), back / (name + suffix))
    rc = run(back, "cpp", [cpp, "-r", "restart.dat", "-s", "1"])
    result = back / "DATA"
    checks = [not rc and rows(result) == (hdr, data[1:]),
              not rc and (result / "final_coords.xyz").read_bytes() == (original / "DATA/final_coords.xyz").read_bytes(),
              not rc and (result / "rng_state").read_bytes() == (original / "DATA/rng_state").read_bytes()]
    table.writerow(["back", 1, rc] + [int(i) for i in checks] + ["-", "-"])
    passes.append(all(checks))
assert all(passes)
