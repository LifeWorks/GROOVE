"""Run the installed first project guide in Bash and Fish, then read back both products."""
import csv
from decimal import Decimal
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import xml.etree.ElementTree as ET


def points(path):
    with path.open(encoding="utf8", newline="") as stream:
        rows = csv.reader(stream)
        assert next(rows) == ["Time (s)", "A(c)"]
        return [(Decimal(t), int(c)) for t, c in rows]


def main(guide, out):
    assert os.environ.get("PBS_JOBID") and __debug__
    body = (guide / "docs/first-project.md").read_text(encoding="utf8")
    snippet, = re.findall(r"^```bash\n(.*?)^```$", body, re.S | re.M)
    reference = points(guide / "rust/reports/stable10/first-run/counts.csv")
    assert reference == [(i * Decimal("3e-7"), v) for i, v in enumerate((3, 2, 3, 2, 3))]
    expected = json.loads((Path(__file__).parents[1] / "src/workflow/example.json").read_bytes())
    for shell, options in [("bash", ["--noprofile", "--norc", "-eu"]), ("fish", ["--no-config"])]:
        work = out / shell
        work.mkdir()
        # Check every line separately so an intermediate nonzero exit also fails in Fish.
        for line in snippet.strip().splitlines():
            subprocess.run([shell, *options, "-c", line], cwd=work, check=True)
        for name, data in expected["files"].items():
            assert (work / "workspace" / name).read_bytes() == data.encode()
        assert points(work / "counts.csv") == reference
        plot = ET.parse(work / "counts.svg").getroot()
        assert "Free c sites" in "".join(plot.itertext())
        assert (work / "DATA/restart.rsdat").is_file()
        print("PASS", shell, "first-project guide, exact inputs, five timestamps and counts, SVG")
    for name in ("counts.csv", "counts.svg", "DATA/restart.rsdat"):
        assert (out / "bash" / name).read_bytes() == (out / "fish" / name).read_bytes()


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
