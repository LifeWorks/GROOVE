"""Retain unmodified C++ records and one subsequent frame for v15 tests."""
from pathlib import Path
import sys


def extract(original, extra, dest):
    dest.mkdir(parents=True, exist_ok=True)
    (dest / ".gitattributes").write_text("*.txt binary\n*.bin binary\n")
    for source, name, step in [(original, "legacy_held1", 1), (original, "small_escape2", 1),
                               (extra, "legacy_held10", 4), (extra, "legacy_partial9", 8),
                               (extra, "legacy_partial4", 8), (extra, "small_partial1", 4)]:
        src = source / name
        pairs = src / "RESTARTS"
        for n in (step, step+1):
            rng = (pairs / f"rng_state{n}").read_bytes()
            text = (pairs / f"restart{n}.dat").read_bytes()
            if len(rng) != 5000 or f"currItr = {n}".encode() not in text.splitlines():
                raise ValueError((name, n))
            (dest / f"{name}-{n}.bin").write_bytes(rng)
            (dest / f"{name}-{n}.txt").write_bytes(text)
        rows = (src / "DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)
        i = (step+1)*10
        if int(rows[i]) != 8 or rows[i+1].strip() != f"iteration: {step+1}".encode():
            raise ValueError(name)
        (dest / f"{name}-{step+1}.xyz.txt").write_bytes(b"".join(rows[i+2:i+10]))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
