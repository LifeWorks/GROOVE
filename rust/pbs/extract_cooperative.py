"""Freeze three-site C++ traces, checking input edits and duplicate endpoints."""
from pathlib import Path
import sys

from assembly_reference import extract_tables

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
src = root / "sample_inputs/clathrin_coat/cooperative_flat_clat.dir"
out = root / "rust/tests/fixtures/branches"
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
base = (src / "parms.inp").read_text()
assert (run / "original/parms.inp").read_text() == base.replace(
    "start parameters", "start parameters\n    checkPoint = 1\n    transitionWrite = 1")
for mode in ["free", "same", "distinct", "cycle", "population"]:
    source = run / mode
    name = "coop-" + mode
    model = base.replace("start parameters", "start parameters\n    checkPoint = 1")
    model = model.replace("    nItr = 2\n", "    nItr = 11\n")
    if mode != "population":
        model = model.replace("clat : 100", "clat : 2")
    if mode not in ("free", "population"):
        model = model.replace("onRate3Dka = 0.00332", "onRate3Dka = 1e7")
        off = "1e9" if mode == "cycle" else "0"
        model = model.replace("offRatekb = 1.00022", "offRatekb = " + off)
        (out / (name + ".txt")).write_bytes((source / "start.txt").read_bytes())
    assert (source / "short.inp").read_text() == "\n".join(
        line.rstrip() for line in model.splitlines()).rstrip() + "\n"
    assert (source / "clat.mol").read_bytes() == (src / "clat.mol").read_bytes()
    trace = (source / "cpp.trace").read_text()
    assert len(trace.splitlines()) == 12
    (out / (name + ".trace")).write_text(trace)
    data = extract_tables(source, out, name)
    rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
    assert len(rows) == 13 and rows[-1] == rows[-2]
    (out / (name + "-observables.txt")).write_text("".join(rows[:-1]))
    if mode == "population":
        for table in ("copy_numbers_time.dat", "trajectory.xyz", "observables_time.dat"):
            first = (run / "original/DATA" / table).read_bytes().splitlines(keepends=True)
            assert (data / table).read_bytes().startswith(b"".join(first[:-402 if table == "trajectory.xyz" else -1]))
