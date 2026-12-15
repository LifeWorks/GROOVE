"""Reuse pre-add traces and verify the second segment from both radii."""
from pathlib import Path
import sys

from extract_add import extract_after
from sphere_rod import cases, prepare

run, reference = (Path(x).resolve() for x in sys.argv[1:])
for folder in (run, reference):
    assert (folder / "job.log").read_text().splitlines()[-1] == "exit=0"
fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures"
out = fixtures / "add"
for label, (directory, _) in cases.items():
    for mode in ("free", "capture", "population"):
        name = label + "-" + mode
        before = reference / name
        after = run / name
        model, copies, coords, _ = prepare(label, mode)
        assert (before / "short.inp").read_text() == model
        assert (before / "cpp.trace").read_bytes() == (fixtures / "sphere_rod" / (name+".trace")).read_bytes()
        text = (directory / "add.inp").read_text().replace("20000000", "21")
        text = text.replace("B : 100", f"B : {copies}")
        assert (after / "add.inp").read_text() == text
        clean = "\n".join(row.rstrip() for row in text.splitlines()).strip()+"\n"
        target = out / f"sphere-{copies}.inp"
        if target.exists():
            assert target.read_text() == clean
        target.write_text(clean)
        extract_after(before, after, directory, copies, out, "sphere-"+name)
