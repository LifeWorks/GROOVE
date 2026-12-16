"""Verify the independent input translation and serial reference endpoints."""
from pathlib import Path
import sys

from assembly_reference import extract_tables
from compare_short import expected
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished cooperative reference")
    out.mkdir(parents=True, exist_ok=True)
    folder = root / "sample_inputs/clathrin_coat/cooperative_flat_clat.dir"
    coords = root / "rust/tests/fixtures/branches"
    for tag in ("ten", "flat"):
        for mode in ("population", "near", "same", "distinct", "cycle"):
            case = f"{tag}_{mode}"
            source = run / case
            copies = 100 if mode == "population" else 2
            if copies == 2:
                kind = "distinct" if mode == "distinct" else "same"
                assert (source / "start.txt").read_bytes() == (coords / f"coop-{kind}.txt").read_bytes()
            assert (source / "clat.mol").read_bytes() == (folder / "clat.mol").read_bytes()
            legacy = (source / "legacy.inp").read_text()
            modern = (source / "short.inp").read_text()
            reverse = modern.replace(f"clat : {copies}\n", "clat\n")
            assert reverse.replace("onRate3Dka", "onRate").replace("offRatekb", "offRate") == legacy
            data = extract_tables(source, out, case)
            rows = expected("observables_time.dat", (data / "observables_time.dat").read_bytes())
            assert rows[0] == b"Time (s),leg\n"
            trace = (source / "cpp.trace").read_text().splitlines()
            assert len(trace) == len(rows) == 12
            for step, row in enumerate(trace[1:]):
                time, *values = row.split()[2].split(",")
                a, b, c, aa, bb, cc, ab, ac, bc = map(int, values)
                assert a+2*aa+ab+ac == b+2*bb+ab+bc == c+2*cc+ac+bc == copies
                total = aa+bb+cc+ab+ac+bc
                assert total == (step % 2 if mode == "cycle" else int(step > 0 and mode in ("same", "distinct")))
                assert rows[step+1] == f"{time},{total}\n".encode()
            (out / f"{case}.trace").write_bytes((source / "cpp.trace").read_bytes())
            (out / f"{case}-observables.txt").write_bytes(b"".join(rows))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
