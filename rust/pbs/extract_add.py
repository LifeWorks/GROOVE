"""Check both segments of the box extension, preserving source files."""
from pathlib import Path
import struct
import sys

from add_reference import cases, prepare, source
from assembly_reference import extract_case, extract_tables
from extract import digest


def extract_after(before, after, source, copies, out, name):
    assert (after / "restart.dat").read_bytes() == (before / "DATA/restart.dat").read_bytes()
    assert (after / "rng_state").read_bytes() == (before / "DATA/rng_state").read_bytes()
    for mol in source.glob("*.mol"):
        assert mol.read_bytes() == (after / mol.name).read_bytes()
    data = extract_tables(after, out, name)
    rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()
    width = 6*copies+2
    assert len(rows) == width*11 and rows[-width:] == rows[-2*width:-width]
    assert len(counts) == 13 and counts[-1] == counts[-2]
    # The boundary has a count row but no corresponding serial XYZ frame.
    records = [counts[0], f"10 - {counts[1]} -"]
    for i in range(10):
        step = 11+i
        frame = rows[i*width:(i+1)*width]
        assert int(frame[0]) == 9*copies
        assert frame[1].strip() == f"iteration: {step}".encode()
        frame[0] = f"{6*copies}\n".encode()
        state = (after / "RESTARTS" / f"rng_state{step}").read_bytes()
        assert len(state) == 5000
        cursor = struct.unpack_from("@i", state, 624*8)[0]
        assert 0 <= cursor <= 624
        records.append(f"{step} {cursor} {counts[i+2]} {digest(b''.join(frame))}")
    (out / (name+".trace")).write_text("\n".join(records)+"\n")


if __name__ == "__main__":
    run = Path(sys.argv[1]).resolve()
    assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
    out = Path(__file__).resolve().parents[1] / "tests/fixtures/add"
    out.mkdir(exist_ok=True)
    for case in cases:
        base, extra, copies, coords = prepare(case)
        before = run / (case+"-before")
        assert (before / "short.inp").read_text() == base
        extract_case(run, None, out, source, case+"-before")
        name = case+"-after"
        after = run / name
        assert (after / "add.inp").read_text() == extra
        extract_after(before, after, source, copies, out, name)
        (out / (name+".inp")).write_text(extra)
