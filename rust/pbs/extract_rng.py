"""Capture a serial point restart, matching GSL state and subsequent blocks."""
from pathlib import Path
import struct
import sys

from extract import digest

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
root = Path(__file__).resolve().parents[2]
out = root / "rust/tests/fixtures/rng"
out.mkdir(exist_ok=True)
for n in (1, 108):
    case = run / str(n)
    assert (case / "A.mol").read_bytes() == (root / "sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol").read_bytes()
    restart = (case / "RESTARTS/restart17.dat").read_text()
    assert "currItr = 17\n" in restart
    for text, filename in [(restart, "restart17.txt"), ((case / "short.inp").read_text(), "short.inp")]:
        (out / f"{n}-{filename}").write_text("\n".join(s.rstrip() for s in text.splitlines()).rstrip()+"\n")
    frames = (case / "DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)
    width = n*2+2
    assert len(frames) == width*5
    trace = []
    for i in range(2, 5):
        frame = frames[i*width:(i+1)*width]
        iteration = int(frame[1].split()[-1])
        trace.append(f"{iteration} {digest(b''.join(frame))}")
    (out / f"{n}-frames.txt").write_text("\n".join(trace)+"\n")
    for step in (17, 34, 39):
        path = case / (f"RESTARTS/rng_state{step}" if step < 39 else "DATA/rng_state")
        data = path.read_bytes()
        words = struct.unpack("<624QI4x", data)
        assert max(words[:-1]) <= 0xffffffff and any(words[:-1]) and words[-1] <= 624
        (out / f"{n}-rng{step}.bin").write_bytes(data)
