"""Freeze shared observable counts together with the seven-site traces."""
from assembly_reference import extract_case
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/branches"
out.mkdir(exist_ok=True)
for label in ("1", "0.2", "100"):
    for mode in ("free", "population", "same", "distinct", "cycle"):
        if label != "1" and mode not in ("population", "free"):
            continue
        case = label + "-" + mode
        data = extract_case(run, root, out, "clathrin", case)
        rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
        assert len(rows) == 13 and rows[-1] == rows[-2]
        (out / (case + "-observables.txt")).write_text("".join(rows[:-1]))
