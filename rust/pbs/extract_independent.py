"""Freeze serial source and sink controls, retaining the raw XYZ header."""
from pathlib import Path
import sys

from extract import digest

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
root = Path(__file__).resolve().parents[2]
out = root / "rust/tests/fixtures/independent"
out.mkdir(exist_ok=True)
for name, steps in (("zero", 10), ("reuse", 7), ("growth", 10)):
    work = run / name
    for path in (root / "sample_inputs/VALIDATE_SUITE/create_destroy").glob("*.mol"):
        assert path.read_bytes() == (work / path.name).read_bytes()
    text = (work / "cpp.inp").read_text().replace("    transitionWrite = 1\n", "")
    assert text == (work / "short.inp").read_text().replace("start parameters","start parameters\n    RNGwrite = true")
    data = work / "DATA"
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()
    xyz = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    assert len(counts) == steps+3 and counts[-1] == counts[-2]
    rows = [counts[0]]
    for i, count in enumerate(counts[1:-1]):
        size = 2 * sum(map(int, count.split(",")[1:]))
        frame, xyz = xyz[:size+2], xyz[size+2:]
        assert int(frame[0]) >= size and int(frame[0]) % 2 == 0
        assert len(frame) == size+2 and frame[1].strip() == f"iteration: {i}".encode()
        stream = "-"
        if i:
            state = (work / "RESTARTS" / f"rng_state{i}").read_bytes()
            assert len(state) == 5000
            stream = digest(state)
        rows.append(f"{i} {count} {int(frame[0])} {digest(b''.join(frame))} {stream}")
    assert xyz == frame and (data / "rng_state").read_bytes() == state
    (out / f"{name}.inp").write_text(text)
    (out / f"{name}.trace").write_text("\n".join(rows)+"\n")

    # Keep the exact text (including NUL state labels) and matching binary
    # GSL stream. Each sample has both removable and nonremovable types.
    split = {"reuse": 3, "growth": 1, "zero": 2}[name]
    checkpoints = work / "RESTARTS"
    serial = (checkpoints / f"restart{split}.dat").read_bytes()
    state = (checkpoints / f"rng_state{split}").read_bytes()
    assert f"currItr = {split}\n".encode() in serial
    assert digest(state) == rows[1+split].split()[-1]
    (out / f"{name}-restart{split}.txt").write_bytes(serial)
    (out / f"{name}-rng{split}.bin").write_bytes(state)
