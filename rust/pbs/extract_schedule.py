"""Preserve the common frames and output schedule of parameter-only restarts."""
from pathlib import Path
import sys

from extract import digest

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = Path(__file__).resolve().parents[1] / "tests/fixtures/rng"
for n in (1, 108):
    base = run / str(n)
    assert (base / "after/add.inp").read_bytes() == (out / "schedule.inp").read_bytes()
    assert (base / "before/short.inp").read_bytes() == (out / f"{n}-short.inp").read_bytes()
    for file in ("restart.dat", "rng_state"):
        assert (base / "after" / file).read_bytes() == (base / "before/DATA" / file).read_bytes()
    width = 2 + n*2
    data = base / "after/DATA"
    rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    assert len(rows) == width*4
    records = []
    for i, step in enumerate((42, 49, 56, 59)):
        frame = rows[i*width:(i+1)*width]
        assert frame[1].strip() == f"iteration: {step}".encode()
        records.append(f"{step} {digest(b''.join(frame))}")
    (out / f"{n}-extended.txt").write_text("\n".join(records)+"\n")
    counts = (data / "copy_numbers_time.dat").read_bytes()
    assert len(counts.splitlines()) == 8
    (out / f"{n}-extended.csv").write_bytes(counts)
    state = (data / "rng_state").read_bytes()
    assert len(state) == 5000 and state == (base / "full/DATA/rng_state").read_bytes()
    (out / f"{n}-rng59.bin").write_bytes(state)
