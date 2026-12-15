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
    if implicit:
        continue
    modes = ["free", "population"]
    if label == "fast":
        modes += ["pair", "paircycle", "mem", "memcycle"]
    for mode in modes:
        extract_case(run, root, out, "mem_localization/" + folder, label + "-" + mode)
