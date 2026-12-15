"""Freeze implicit plane traces and verify the repeated terminal records."""
from assembly_reference import extract_case
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/implicit"
out.mkdir(exist_ok=True)
for name in ("free", "near", "contact", "cycle", "population"):
    extract_case(run, root, out, "implicit_lipid", name)
