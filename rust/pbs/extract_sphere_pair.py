"""Save the two guarded serial sphere comparison tables and trajectory digests."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from sphere_pair import cases, prepare, templates

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
assert "if (membraneObject.implicitLipid)" in (run / "sweep.diff").read_text()
out = Path(__file__).resolve().parents[1] / "tests/fixtures/sphere_pair"
out.mkdir(exist_ok=True)
for name in cases:
    model, copies, coords = prepare(name)
    assert (run / name / "short.inp").read_text() == model
    if coords:
        assert (run / name / "start.txt").read_text() == coords
    data = extract_case(run, None, out, templates, name)
    xyz = (data / "trajectory.xyz").read_text().splitlines()
    assert len(xyz) == 12 * (2 + 2*copies)
