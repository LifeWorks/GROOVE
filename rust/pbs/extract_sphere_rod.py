"""Extract the two-site spherical pre-add cases with their serial XYZ hashes."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from extract import digest
from sphere_rod import cases, modes, prepare

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = Path(__file__).resolve().parents[1] / "tests/fixtures/sphere_rod"
out.mkdir(exist_ok=True)
for label in cases:
    for mode in modes:
        name = label + "-" + mode
        model, copies, coords, directory = prepare(label, mode)
        assert (run / name / "short.inp").read_text() == model
        if coords:
            assert (run / name / "start.txt").read_text() == coords
        data = extract_case(run, None, out, directory, name)
        rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
        width = 3*copies + 2
        assert len(rows) == 12 * width and rows[-width:] == rows[-2*width:-width]
        trace = (out / (name + ".trace")).read_text().splitlines()
        for step in range(11):
            frame = b"".join(rows[step*width:(step+1)*width])
            assert trace[step+1].endswith(" " + digest(frame))
        if mode == "cycle" or name == "large-capture":
            (out / (name + ".xyz")).write_bytes(b"".join(rows[:-width]))
