"""Keep the initial order, state history and motion of each serial control."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete state-pair reference")
    out.mkdir(parents=True, exist_ok=True)
    for name in ("A.mol", "Phos.mol"):
        if (root / "sample_inputs/auto_phos" / name).read_bytes() != (run / "population" / name).read_bytes():
            raise ValueError("original population template mismatch")
    (out / "population.trace").write_bytes((run / "population/cpp.trace").read_bytes())
    for case in ("left", "right", "cycle", "partial", "free", "chance"):
        extract_case(run, root, out, "unimolecular_reverse", case)
        path = out / f"{case}.inp"
        rows = (line.split("#", 1)[0].rstrip() for line in path.read_text().splitlines())
        path.write_text("".join(row + "\n" for row in rows if row))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
