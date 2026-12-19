"""Extract the small offline reader cases from a completed cross.pbs or slab.pbs job."""
from pathlib import Path
import sys


def compact(path):
    # Match the 4-bin templates in tests/coupled.rs. These cases have
    # at most two copies of the tracked type. Never discard nonzero entries.
    before, rest = path.read_bytes().split(b"#Reactions", 1)
    rows = before.splitlines(keepends=True)
    header = b"0 0 0 0 1 1 500 0 0 0 -1"
    prefix = b"".join(rows[:-1002])
    if prefix.count(header) != 1 or any(x.strip() != b"0" for x in rows[-998:-502]):
        raise ValueError(path)
    matrix = [row.split() for row in rows[-501:-1]]
    if any(len(row) != 500 or any(x != b"0" for x in row[4 if i < 4 else 0:])
           for i, row in enumerate(matrix)):
        raise ValueError(path)
    small = b"".join(b" " + b" ".join(row[:4]) + b"\n" for row in matrix[:4])
    return (prefix.replace(header, header.replace(b"500", b"4")) +
            b"".join(rows[-1002:-998]) + b"\n" + small + b"\n#Reactions" + rest)


def extract(root, target, slab=False):
    target.mkdir(parents=True, exist_ok=True)
    (target / ".gitattributes").write_text("*.txt binary\n*.bin binary\n")
    cases = ([("a_bound", 1), ("d_cycle", 1), ("surface3", 1), ("surface4", 1)] if slab else
             [("leg1held", 1), ("join12", 1), ("cycle13", 2), ("bridge_join", 1)])
    for case, n in cases:
        src = root / case
        restarts = src / "RESTARTS"
        for step in (n, n+1):
            (target / f"{case}-{step}.txt").write_bytes(compact(restarts / f"restart{step}.dat"))
            rng = (restarts / f"rng_state{step}").read_bytes()
            if len(rng) != 5000:
                raise ValueError(case)
            (target / f"{case}-{step}.bin").write_bytes(rng)
        lines = (src / "DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)
        size = int(lines[0]) + 2
        i = (n+1)*size
        if int(lines[i+1].split()[1]) != n+1:
            raise ValueError(case)
        (target / f"{case}-{n+1}.xyz.txt").write_bytes(b"".join(lines[i+2:i+size]))


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("target", type=Path)
    parser.add_argument("--slab", action="store_true")
    args = parser.parse_args()
    extract(args.source, args.target, args.slab)
