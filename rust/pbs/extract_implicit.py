"""Freeze implicit surface traces and verify the repeated terminal records."""
from assembly_reference import extract_case
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
sphere = sys.argv[2:] == ["--sphere"]
assert sphere or len(sys.argv) == 2
out = root / "rust/tests/fixtures" / ("sphere" if sphere else "implicit")
out.mkdir(exist_ok=True)
for name in ("free", "near", "contact", "cycle", "population"):
    extract_case(run, root, out, "sphere" if sphere else "implicit_lipid", name)
