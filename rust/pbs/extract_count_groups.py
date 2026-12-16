"""Require the four serial input forms to yield identical traces and streams."""
from pathlib import Path
import sys

from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete count group reference")
    base = run / "adjacent"
    forms = ["comma", "lower", "split"]
    for name in ["cpp.trace", "A.mol", "DATA/copy_numbers_time.dat", "DATA/trajectory.xyz"] + [
            f"RESTARTS/rng_state{i}" for i in range(1, 11)]:
        contents = (base / name).read_bytes()
        for form in forms:
            if contents != (run / form / name).read_bytes():
                raise ValueError(f"{form} differs for {name}")
    template = root / "sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol"
    if (base / "A.mol").read_bytes() != template.read_bytes():
        raise ValueError("reference template changed")
    out.mkdir(exist_ok=True, parents=True)
    (out / "groups.trace").write_bytes((base / "cpp.trace").read_bytes())
    lines = (base / "short.inp").read_text().splitlines()
    (out / "groups.inp").write_text("".join(line.rstrip() + "\n" for line in lines))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
