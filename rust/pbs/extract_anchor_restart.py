"""Retain unmodified C++ records and one subsequent frame for v15 tests."""
from pathlib import Path
import sys


def extract(original, extra, dest, cluster=False):
    dest.mkdir(parents=True, exist_ok=True)
    (dest / ".gitattributes").write_text("*.txt binary\n*.bin binary\n")
    cases = [(original, "legacy_held1", 1), (original, "small_escape2", 1),
             (extra, "legacy_held10", 4), (extra, "legacy_partial9", 8),
             (extra, "legacy_partial4", 8), (extra, "small_partial1", 4)]
    if cluster:
        cases = [(original, "cluster_held10", 4), (original, "cluster_partial4", 8),
                 (original, "cluster_escape2", 1), (original, "cluster_growth", 2)]
    for source, name, step in cases:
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
        i = 0
        for _ in range(step+1):
            i += int(rows[i]) + 2
        units = 40 if name == "cluster_growth" else 8
        if int(rows[i]) != units or rows[i+1].strip() != f"iteration: {step+1}".encode():
            raise ValueError(name)
        (dest / f"{name}-{step+1}.xyz.txt").write_bytes(b"".join(rows[i+2:i+2+units]))


if __name__ == "__main__":
    if sys.argv[1:2] == ["--cluster"]:
        extract(Path(sys.argv[2]), None, Path(sys.argv[3]), cluster=True)
    else:
        extract(*map(Path, sys.argv[1:]))
