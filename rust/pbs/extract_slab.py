"""Extract ten-step thin-box controls without copying the large transition tables."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished thin-box reference")
    folder = root / "sample_inputs/secretion_catalyzed_assembly/membrane"
    out.mkdir(parents=True, exist_ok=True)
    pairs = [f"{site}_{case}" for site in "abcd" for case in ("bound", "cycle")]
    for case in ("far", "wall", "capture", *pairs, *(f"surface{i}" for i in range(1, 9)),
                 "kd1", "kd10", "kd100", "kd500"):
        full = case.startswith("kd")
        data = extract_case(run, None, out, folder / (case if full else "kd1"), case)
        if not (data / "transition_matrix_time.dat").stat().st_size:
            raise ValueError(f"missing transition data in {case}")
        trace = (out / f"{case}.trace").read_text().splitlines()
        n = 200 if full else 2
        for row in trace[1:]:
            free, a, b, c, d, m, tip, am, aa, bb, cc, dd, nn = map(
                int, row.split()[2].split(",")[1:])
            if (free + am != 5000 or m + am != n or tip != n or nn
                    or [a + 2*aa, b + 2*bb, c + 2*cc, d + 2*dd] != [n]*4):
                raise ValueError(f"population mismatch in {case}")
        if full:
            xyz = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
            frame = xyz[14020:15422]
            blocks = b"".join(frame[58:65] + frame[100:107])
            path = out / "overlap.xyz"
            if case == "kd1":
                path.write_bytes(blocks)
            elif path.read_bytes() != blocks:
                raise ValueError("inconsistent serial overlap")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
