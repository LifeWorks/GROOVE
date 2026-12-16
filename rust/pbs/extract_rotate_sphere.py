"""Regenerate short spherical trajectory fixtures from the serial binary."""
from pathlib import Path
import sys

from rotate_sphere import BASE


def extract(run, dest):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete reference")
    original = (BASE / "parms.inp").read_text().splitlines()
    index = original.index("start parameters") + 1
    original.insert(index, "    checkPoint = 1")
    dest.mkdir(parents=True, exist_ok=True)
    for name in ("random", "origin", "wall", "pole", "population", "release", "far", "equal", "distinct"):
        src = run / name
        short = (src / "short.inp").read_text().splitlines()
        if len(short) != len(original) or any(
            (src / mol.name).read_bytes() != mol.read_bytes() for mol in BASE.glob("*.mol")
        ):
            raise ValueError(f"changed input for {name}")
        edits = f"+{index} {original[index]}\n"
        edits += "".join(f"{i} {line.rstrip()}\n" for i, line in enumerate(short) if line != original[i])
        coords = (src / "start.txt").read_text() if (src / "start.txt").is_file() else ""
        trace = (src / "cpp.trace").read_text()
        counts = [list(map(int, row.split()[2].split(",")[1:])) for row in trace.splitlines()[1:]]
        expected = {"population": [6,7,8,9,10], "release": [6]}.get(name, [])
        if len(counts) != 11 or [i for i, row in enumerate(counts) if row[6]] != expected:
            raise ValueError(f"unexpected surface history for {name}")
        (dest / f"{name}.case").write_text(edits + "---\n" + coords + "---\n")
        (dest / f"{name}.trace").write_text(trace)


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
