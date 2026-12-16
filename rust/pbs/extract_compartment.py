"""Retain serial references including the zero-rate outside excursion."""
from pathlib import Path
import sys

from compartment import BASE
from extract_adapter import write_case


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete compartment reference")
    out.mkdir(parents=True, exist_ok=True)
    original = (BASE / "clath_compartment.inp").read_text().splitlines()
    singles = [f"{side}{i}" for side in ("inside", "outside") for i in range(4)]
    pairs = [f"pair{i}_{mode}" for i in (1, 2) for mode in ("held", "cycle")]
    for case in ["population", "inside", "outside", "double", *singles, *pairs]:
        base = run / "short" if (run / case / "inr.mol").exists() else BASE
        counts = write_case(run / case, out, base, original, b"Time (s),leg\n")
        path = out / f"{case}.case"
        edits, rest = path.read_text().split("---\n", 1)
        path.write_text("".join(line.rstrip() + "\n" for line in edits.splitlines()) + "---\n" + rest)
        if case in pairs:
            column = 14 if case.startswith("pair1") else 17
            expected = [0] + [1] * 10 if case.endswith("held") else [0, 1] * 5 + [0]
            if [r[column] for r in counts] != expected:
                raise ValueError(f"unexpected pair history in {case}")
            continue
        n = {"population": 100, "double": 2}.get(case, 1)
        if any(len(row) != 21 or row[0] + row[7] != n or any(row[14:]) for row in counts):
            raise ValueError(f"unexpected change in population for {case}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
