"""Store only line deltas, optional supplied centers and frame checksums."""
from pathlib import Path
import sys

from two_sources import BASE


def extract(run, dest):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete reference")
    original = (BASE / "parm.inp").read_text().splitlines()
    dest.mkdir(parents=True, exist_ok=True)
    for name in ("random", "far", "wall", "first", "second", "both", "equal", "distinct"):
        src = run / name
        short = (src / "short.inp").read_text().splitlines()
        if len(short) != len(original) or any(
            (src / mol.name).read_bytes() != mol.read_bytes() for mol in BASE.glob("*.mol")
        ):
            raise ValueError(f"changed input for {name}")
        edits = "".join(f"{i} {line.rstrip()}\n" for i, line in enumerate(short) if line != original[i])
        coords = (src / "start.txt").read_text() if (src / "start.txt").is_file() else ""
        trace = (src / "cpp.trace").read_text()
        counts = [list(map(int, row.split()[2].split(",")[1:])) for row in trace.splitlines()[1:]]
        if len(counts) != 11 or any(len(r) != 23 or r[0] != 4000 or any(r[11:13]) for r in counts):
            raise ValueError(f"unexpected plane history for {name}")
        (dest / f"{name}.case").write_text(edits + "---\n" + coords + "---\n")
        (dest / f"{name}.trace").write_text(trace)


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
