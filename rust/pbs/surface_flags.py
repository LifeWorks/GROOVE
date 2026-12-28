"""One existing input per remaining serial preflight restriction."""
import csv
import os
from pathlib import Path
import shutil
from serial_diagnostic import serial_diagnostic
from transfer_site import root, run, cpp, rust
from surface_actions import configure


def setup(name):
    d = root / name
    inputs = Path("sample_inputs")
    cases = Path("rust/tests/fixtures")
    if name == "sources":
        configure(name)
        text = (d / "model.inp").read_text()
    else:
        d.mkdir()
        if name == "transit":
            source = cases / "compartment/transit"
            text = (source / "model.inp").read_text()
            shutil.copy(source / "initial.txt", d / "coords")
        elif name == "slab":
            source = inputs / "secretion_catalyzed_assembly/membrane/kd1"
            text = (cases / "slab/surface3.inp").read_text()
        elif name == "many":
            source = inputs / "clathrin_invitro_invivo/invitro"
            text = Path("rust/reports/e5cf4c2768ad/cluster_growth.inp").read_text()
            text = text.replace("clat : 1", "clat : 2")
        elif name == "vacant":
            source = inputs / "clathrin_coat/flat_clat-ap2-pip2.dir"
            text = Path("rust/reports/6120304655de/small_chain_held.inp").read_text()
            text = text.replace("clat : 1", "clat : 0")
        for f in source.glob("*.mol"):
            mol = f.read_text()
            if name == "slab":
                mol = mol.replace("transitionMatrixSize = 500", "transitionMatrixSize = 4")
            (d / f.name).write_text(mol)
    if "rngwrite" not in text.lower():
        text = text.replace("start parameters", "start parameters\n    RNGwrite = 1")
    if name in ("transit", "slab", "sources"):
        if "clusterOverlapCheck" in text:
            text = text.replace("clusterOverlapCheck = false", "clusterOverlapCheck = true")
        else:
            text = text.replace("end parameters", "    clusterOverlapCheck = true\nend parameters")
        assert "clusterOverlapCheck = true" in text
    (d / "model.inp").write_text(text)
    return d


def counts(d):
    with (d / "copy_numbers_time.dat").open() as f:
        _, *rows = csv.reader(f)
    if len(rows) >= 2 and rows[-1] == rows[-2]:
        rows.pop()
    return rows


def exercise(name, table):
    d = setup(name)
    args = ["-f", "model.inp", "-s", "123"]
    if (d / "coords").exists() and (d / "coords").stat().st_size:
        args.extend(["-c", "coords"])
    source = os.environ.get("STOCK_JOB")
    if source:
        ref = root.parent / (source + ".bcm11") / name
        for f in d.iterdir():
            assert f.read_bytes() == (ref / f.name).read_bytes()
    else:
        ref = d
        rc = run(d, "cpp", [cpp, *args])
        if rc or not (d / "RESTARTS/restart1.dat").is_file():
            table.writerow([name, "original", rc, "-", "-", "-"])
            return False
    expected = counts(ref / "DATA")
    assert len(expected) == 11
    checks = []

    def compare(mode, k, rc, result):
        if rc:
            print(name, mode, rc, (d / (mode + ".log")).read_text().splitlines()[-1:])
            table.writerow([name, mode, rc, "-", "-", "-"])
            checks.append(False)
            return
        values = [counts(result) == expected[k:]]
        for f in ("final_coords.xyz", "rng_state"):
            values.append((result / f).read_bytes() == (ref / "DATA" / f).read_bytes())
        table.writerow([name, mode, rc, *map(int, values)])
        checks.append(all(values))

    def attempt(mode, options, k):
        cmd = [rust, *options, "--serial-neighbors", "--out", mode]
        rc = run(d, mode, cmd)
        compare(mode, k, rc, d / mode)
        return rc

    attempt("native", args, 0)
    failed = attempt("export", [*args, "--export-cpp"], 0)
    for mode, base in (("stock", ref), ("tagged", d / "export")):
        if failed and mode == "tagged":
            continue
        cut = base / "RESTARTS"
        attempt(mode, ["-f", "model.inp", "--import-cpp", cut / "restart1.dat",
                       "--cpp-rng", cut / "rng_state1", "--export-cpp"], 1)
    if not failed and name != "transit":
        back = d / "back"
        back.mkdir()
        shutil.copy(cut / "restart1.dat", back / "restart.dat")
        shutil.copy(cut / "rng_state1", back / "rng_state")
        rc = run(back, "cpp", [cpp, "-r", "restart.dat", "-s", "123"])
        if rc:
            shutil.copy(back / "cpp.log", d / "back.log")
        compare("back", 1, rc, back / "DATA")
    return all(checks)


def declarations():
    prev = root.parent / (os.environ["VERIFY_JOB"] + ".bcm11")
    ref = root.parent / (os.environ["STOCK_JOB"] + ".bcm11")
    assert "exit=0" in (prev / "job.log").read_text().splitlines()
    with (root / "declarations.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow(["case", "header", "control", "changed", "exit", "diagnostic"])
        for name in ("many", "slab", "transit", "vacant"):
            d = setup(name)
            previous = prev / name
            for f in d.iterdir():
                assert f.read_bytes() == (previous / f.name).read_bytes()
            header = (ref / name / "DATA/copy_numbers_time.dat").read_bytes().splitlines()[0]
            for mode in ("native", "export", "stock", "tagged"):
                assert (previous / mode / "copy_numbers_time.dat").read_bytes().splitlines()[0] == header
            src = previous / "export/RESTARTS"
            text = (src / "restart1.dat").read_bytes()
            before, after = {
                "many": (b"numComplexs = 2", b"numComplexs = 1"),
                "slab": (b"clusterOverlapCheck = 1", b"clusterOverlapCheck = 0"),
                "transit": (b"clusterOverlapCheck = 1", b"clusterOverlapCheck = 0"),
                "vacant": (b"#MolTemplates\n3 1 1 0", b"#MolTemplates\n3 1 1 1"),
            }[name]
            assert text.count(before) == 1
            path = d / "original.dat"
            for mode in ("control", "altered"):
                path.write_bytes(text if mode == "control" else text.replace(before, after))
                rc = run(d, mode, [rust, "-f", "model.inp", "--serial-neighbors",
                                   "--import-cpp", path, "--cpp-rng", src / "rng_state1",
                                   "--export-cpp", "--until", "1", "--out", mode])
                if mode == "control":
                    assert rc == 0
                else:
                    reason = (d / "altered.log").read_text().splitlines()[-1]
                    table.writerow([name, 1, 0, before.split()[0].decode(), rc, reason])
                    assert rc == 1 and serial_diagnostic(reason) is not None


if os.environ.get("VERIFY_JOB"):
    declarations()
    raise SystemExit(0)

with (root / "flags.tsv").open("w", buffering=1) as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow(["case", "mode", "exit", "counts", "pose", "rng"])
    cases = os.environ.get("CASES", "many.slab.sources.transit.vacant").split(".")
    assert all([exercise(name, table) for name in cases])
