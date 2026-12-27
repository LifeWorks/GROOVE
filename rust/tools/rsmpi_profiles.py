"""Validate per-rank collective totals for the ten-step rsmpi box fixture."""

from pathlib import Path
import re
import sys

ADAPTERS = ("nerdss-rs-rsmpi", "nerdss-rs-rsmpi-hybrid")
CALLS = {"scatter": 0, "gather": 0, "alltoall": 0, "allgather": 26, "broadcast": 0}
LINE = re.compile(r"collective_profile ([0-9]+) ([a-z]+) ([0-9]+) ([0-9]+)")


def rank_totals(path, rank):
    totals = {}
    for line in path.read_text().splitlines():
        if "collective_profile" not in line:
            continue
        match = LINE.fullmatch(line)
        if not match:
            raise ValueError(f"{path} has a malformed record {line!r}")
        owner, family, calls, nanos = match.groups()
        if owner != str(rank) or family in totals or CALLS.get(family) != int(calls):
            raise ValueError(f"{path} has an unexpected record {line!r}")
        if int(calls) == 0 and int(nanos) != 0:
            raise ValueError(f"{path} has time for an unused collective {line!r}")
        totals[family] = int(nanos)
    if totals.keys() != CALLS.keys():
        raise ValueError(f"{path} lacks {sorted(CALLS.keys() - totals.keys())}")
    return totals


def table(root):
    rows = ["adapter\trank\tfamily\tcalls\tnanoseconds"]
    for exe in ADAPTERS:
        folder = root / exe
        files = [folder / f"{rank}.stderr" for rank in range(4)]
        if set(folder.glob("*.stderr")) != set(files):
            raise ValueError(f"{folder} requires exactly four rank logs")
        for rank, path in enumerate(files):
            totals = rank_totals(path, rank)
            for family, calls in CALLS.items():
                rows.append(f"{exe}\t{rank}\t{family}\t{calls}\t{totals[family]}")
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: rsmpi_profiles.py PROFILE_DIRECTORY")
    sys.stdout.write(table(Path(sys.argv[1])))
