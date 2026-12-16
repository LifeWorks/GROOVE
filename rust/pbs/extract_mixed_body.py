"""Extract the serial unequal-width assembly controls and output tables."""
from pathlib import Path
import sys

from assembly_reference import extract_case, extract_tables


def extract(run, out, repeats):
    for job in (run, repeats):
        if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
            raise ValueError("incomplete reference")
    folder = Path(__file__).resolve().parents[2] / "sample_inputs/clathrin_invitro_invivo/curved_clathrin_solution"
    out.mkdir(parents=True, exist_ok=True)
    for case in ("far", "near", "contact", "cycle", "population", "seed11"):
        if case == "seed11":
            source = repeats / "11/cycle"
            for file in ("short.inp", "ap2.mol", "clat.mol"):
                if (source / file).read_bytes() != (run / "cycle" / file).read_bytes():
                    raise ValueError(f"cycle input differs for {file}")
            for file in ("cpp.trace", "start.txt"):
                (out / (case + Path(file).suffix)).write_bytes((source / file).read_bytes())
            data = extract_tables(source, out, case)
        else:
            data = extract_case(run, None, out, folder, case)
        rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
        if len(rows) != 13 or rows[-1] != rows[-2]:
            raise ValueError(f"expected repeated endpoint for {case}")
        (out / f"{case}-observables.txt").write_text("".join(rows[:-1]))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
