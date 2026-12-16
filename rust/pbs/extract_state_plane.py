"""Validate independent copy balances for the four-type explicit plane."""
from pathlib import Path
import sys

from extract_adapter import write_case
from state_plane import BASE


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished state comparison")
    original = (BASE / "parms_clat_enzyme.inp").read_text().splitlines()
    out.mkdir(parents=True, exist_ok=True)
    for case in ("population", "random", "far", "switch", "plane", "release",
                 "ordinary", "survive", "side", "arm1", "arm2", "arm3"):
        rows = write_case(run / case, out, BASE, original, b"Time (s),ap2Mem,leg,pip2P\n")
        expected = (6000, 300, 100, 10) if case == "population" else (1, 1, 1, 1)
        for r in rows:
            if (r[0]+r[1]+r[13], r[2]+r[13], r[8]+r[14], r[11]+r[23]) != expected:
                raise ValueError(f"unbalanced counts in {case}")
        if case == "switch" and [r[1] for r in rows] != [0]+[1]*10:
            raise ValueError("no one-step conversion")
        if case == "release" and [r[13] for r in rows] != [0, 1]*5+[0]:
            raise ValueError("no binding cycle")
        col = {"plane": 13, "side": 23, "arm1": 14, "arm2": 15, "arm3": 16}.get(case)
        if col is not None and rows[-1][col] != 1:
            raise ValueError(f"missing target link in {case}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
