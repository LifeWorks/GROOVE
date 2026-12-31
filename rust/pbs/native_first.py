"""Check exported scientific values and units outside the installed first-run GUI."""
import csv
from decimal import Decimal
import json
from pathlib import Path
from struct import unpack
import xml.etree.ElementTree as ET


def rows(path):
    with path.open(encoding="utf-8", newline="") as stream:
        table = csv.reader(stream)
        header = next(table)
        time, site = header.index("Time (s)"), header.index("A(c)")
        return [(Decimal(row[time]), int(row[site])) for row in table]


project = Path("workspace")
run = project / "runs-001/1"
export = project / "export-001"
record = json.loads((run / "run.json").read_bytes())
info = json.loads((export / "provenance.json").read_bytes())
assert record["status"] == "completed" and record["effective_seed"] == 123
assert record["groove_version"] == info["groove_version"]
points = rows(export / "counts.csv")
assert points == rows(run / "DATA/copy_numbers_time.dat") == rows(Path("reference/copy_numbers_time.dat"))
assert len(points) == info["rows"] == 5
assert info["analysis"] == "Copy numbers" and info["csv_columns"] == ["A(c)"]
assert info["data_axis"] == "Time (s)" and info["horizontal"] == "Time (µs)"
assert info["horizontal_scale"] == 1e6 and Path(info["source"]) == Path("runs-001/1")
# Windows can name this file with either an extended-length or a drive path.
# Both files must exist. The independent CLI output has identical bytes and
# the same basename, but must never satisfy the export's input identity.
reported, = map(Path, info["inputs"])
actual = run / "DATA/copy_numbers_time.dat"
independent = Path("reference/copy_numbers_time.dat")
assert reported.is_absolute() and reported.samefile(actual)
assert actual.read_bytes() == independent.read_bytes() and not reported.samefile(independent)
print("PASS source file identity and distinct same-name CLI copy, resolved spelling equal",
      reported.resolve() == actual.resolve())
svg = ET.parse(export / "counts.svg").getroot()
assert info["title"] in "".join(svg.itertext()) and info["horizontal"] in "".join(svg.itertext())
png = (export / "counts.png").read_bytes()
assert png.startswith(b"\x89PNG\r\n\x1a\n")
assert unpack(">II", png[16:24]) == (info["width_px"], int(svg.get("height")))
print("PASS five exact A(c) values and times, source, seed, CSV seconds, SVG microseconds and PNG dimensions")
