"""Extract serial reference data without retaining trajectories."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from localization import cases

root = Path(__file__).resolve().parents[2]
out = root / "rust/tests/fixtures/localization"
run = Path(sys.argv[1])
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out.mkdir(exist_ok=True)
for label, folder, implicit in cases:
    modes = ["free", "population"]
    if label in ("fast", "implicit"):
        modes += ["pair", "paircycle", "mem", "memcycle"]
    for mode in modes:
        extract_case(run, root, out, "mem_localization/" + folder, label + "-" + mode)

if len(sys.argv) > 2:
    dense = Path(sys.argv[2])
    assert (dense / "job.log").read_text().splitlines()[-1] == "exit=0"
    for mode in ("capture", "escape"):
        extract_case(dense, root, out, "mem_localization/SmallBox/FastDsol/IL", "implicit-" + mode)
