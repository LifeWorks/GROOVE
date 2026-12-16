"""Retain the matched, gated and active C++ trajectories and geometry."""
from pathlib import Path
import sys

from fallback import BASE, CENTERS
from extract_adapter import write_case


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete reference")
    out.mkdir(parents=True, exist_ok=True)
    original = (BASE / "parmsMacroRate.inp").read_text().splitlines()
    for case in ["random", *[f"{mode}{i}_{seed}" for mode in ("active", "gated", "matched")
                             for i, (seed, *_) in enumerate(CENTERS, 1)]]:
        counts = write_case(run / case, out, run / "files", original, b"Time (s),ap2Mem,leg\n")
        if case.startswith("matched"):
            active = run / case.replace("matched", "active")
            if (run / case / "cpp.trace").read_bytes() != (active / "cpp.trace").read_bytes():
                raise ValueError("inactive default changed the trajectory")
        if case.startswith("gated") and any(any(row[12:]) for row in counts):
            raise ValueError("unexpected gated reaction")
        if case == "active2_3" and [row[14] for row in counts] != [0,0]+[1]*9:
            raise ValueError("missing conditional event")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
