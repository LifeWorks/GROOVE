"""Serial comparisons for equal mobility and omitted loop cooperation."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from branches import variants
from equal_localization import modes, source

equal, coats = (Path(x).resolve() for x in sys.argv[1:])
for job in (equal, coats):
    assert (job / "job.log").read_text().splitlines()[-1] == "exit=0"
fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures"
for mode in modes:
    data = extract_case(equal, None, fixtures / "localization", source, "equal-"+mode)
    if mode == "mem":
        rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
        assert len(rows) == 120 and rows[-10:] == rows[-20:-10]
        (fixtures / "localization/equal-mem-xyz.txt").write_bytes(b"".join(rows[:-10]))
out = fixtures / "branches"
for label, (file, sites) in variants.items():
    for mode in ("free", "population", "same", "distinct", "cycle"):
        name = label+"-"+mode
        data = extract_case(coats, None, out, file.parent, name)
        rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
        assert len(rows) == 13 and rows[-1] == rows[-2]
        assert rows[0].strip() == "Time (s),leg"
        (out / (name+"-observables.txt")).write_text("".join(rows[:-1]))
