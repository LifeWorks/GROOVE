"""Validate the duplicate C++ endpoints before freezing two-site records."""
from assembly_reference import extract_case
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/sites"
out.mkdir(exist_ok=True)
for template in ("homoTrimer", "hexamer"):
    for name in ("free", "contact", "cycle", "population"):
        case = template + "-" + name
        extract_case(run, root, out, template, case)
