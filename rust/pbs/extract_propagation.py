"""Retain raw serial digests and normalize only the sign of printed zero."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from extract import digest
from propagation import cases, modes, root

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = Path(__file__).resolve().parents[1] / "tests/fixtures/propagation"
out.mkdir(exist_ok=True)
for label, directory in cases.items():
    for mode in modes:
        name = label + "-" + mode
        data = extract_case(run, None, out, root / directory, name)
        path = out / (name + ".trace")
        lines = path.read_text().splitlines()
        rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
        width = int(rows[0]) + 2
        assert len(rows) == 12 * width
        assert rows[-width:] == rows[-2*width:-width]
        for i in range(11):
            frame = b"".join(rows[i*width:(i+1)*width])
            assert lines[i+1].endswith(" " + digest(frame))
            normalized = frame.replace(b" -0.000000", b"  0.000000")
            if frame != normalized:
                lines[i+1] += " " + digest(normalized)
        path.write_text("\n".join(lines) + "\n")
