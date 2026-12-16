"""Freeze serial logs and use copy numbers to identify missing plane captures."""
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
root = Path(__file__).resolve().parents[2]
fixtures = root / "rust/tests/fixtures"
out = fixtures / "bond_events"
out.mkdir(exist_ok=True)
for case, source in {
    "pair": "bonded/pair/short",
    "two": "sites/homoTrimer-cycle",
    "seven": "branches/1-cycle",
    "convert": "coupled/convert",
    "dual": "network/dual",
    "implicit": "implicit/cycle",
    "sphere": "sphere/cycle",
    "explicit": "localization/fast-memcycle",
    "anchors": "localization/implicit-memcycle",
    "rods": "localization/implicit-paircycle",
}.items():
    inp = (fixtures / (source + ".inp")).read_text()
    coords = "bonded/pair/start" if case == "pair" else source
    assert (fixtures / (coords + ".txt")).read_bytes() == (run / case / "start.txt").read_bytes()
    assert (run / case / "short.inp").read_text() == inp.replace(
        "start parameters", "start parameters\n    assocDissocWrite = true")
    data = run / case / "DATA"
    log = (data / "assoc_dissoc_time.dat").read_text()
    (out / (case + ".txt")).write_text(log)
    if case == "implicit":
        rows = (data / "copy_numbers_time.dat").read_text().splitlines()
        assert len(rows) == 13 and rows[-1] == rows[-2]
        occupied = [int(row.split(",")[-1]) for row in rows[1:-1]]
        assert set(occupied) == {0, 1}
        records = []
        for i, (a, b) in enumerate(zip(occupied, occupied[1:]), 1):
            if a != b:
                event = "BOND" if b else "BREAK"
                records.append(f"ITR:{i},{event},B,1,1,IL,0,0\n")
        assert "".join(row for row in records if ",BREAK," in row) == log
        (out / "implicit-from-counts.txt").write_text("".join(records))
