"""Keep original step-one explicit plane restarts and the next printed frame."""
from pathlib import Path
import sys


def extract(src, dst):
    dst.mkdir(parents=True, exist_ok=True)
    (dst / ".gitattributes").write_text("*.txt binary\n*.bin binary\n")
    for name in ("small_chain_held", "small_survive", "large_chain_cycle",
                 "large_plane_cycle", "small_pair12_held"):
        root = src / name
        text = (root / "RESTARTS/restart1.dat").read_bytes()
        if b"currItr = 1" not in text.splitlines() or b"numLipids = 1" not in text.splitlines():
            raise ValueError(name)
        (dst / f"{name}.txt").write_bytes(text)
        for step in (1, 2):
            data = (root / f"RESTARTS/rng_state{step}").read_bytes()
            if len(data) != 5000:
                raise ValueError(name)
            (dst / f"{name}-{step}.bin").write_bytes(data)
        rows = (root / "DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)
        width = int(rows[0]) + 2
        if rows[2*width+1].strip() != b"iteration: 2":
            raise ValueError(name)
        (dst / f"{name}.xyz.txt").write_bytes(b"".join(rows[2*width+2:3*width]))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
