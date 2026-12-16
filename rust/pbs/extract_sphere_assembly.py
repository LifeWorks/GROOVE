"""Freeze the guarded bulk assembly controls, including true wall bounces."""
from math import dist, hypot
from pathlib import Path
import sys

from assembly_reference import extract_tables
from sphere_assembly import cases, prepare, root

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/sphere_assembly"
out.mkdir(exist_ok=True)
for label in cases:
    for mode in ("free", "bound", "cycle", "wall", "bounce"):
        name = label + "-" + mode
        src = run / name
        templates, model, coords, sites = prepare(label, mode)
        for mol in templates.glob("*.mol"):
            assert mol.read_bytes() == (src / mol.name).read_bytes()
        assert (src / "short.inp").read_text() == model
        inp = out / (label + ("-cycle" if mode == "cycle" else "") + ".inp")
        if mode in ("free", "cycle"):
            inp.write_text(model)
        else:
            assert inp.read_text() == model
        if coords:
            assert (src / "start.txt").read_text() == coords
            path = out / (label + ("-bound" if mode == "cycle" else "-" + mode) + ".txt")
            if mode == "cycle":
                assert path.read_text() == coords
            else:
                path.write_text(coords)
        trace = (src / "cpp.trace").read_text()
        assert len(trace.splitlines()) == 12
        (out / (name + ".trace")).write_text(trace)
        data = extract_tables(src, out, name)
        if sites == 7:
            rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
            assert len(rows) == 13 and rows[-1] == rows[-2]
            (out / (name + "-observables.txt")).write_text("".join(rows[:-1]))
        points = [[float(x) for x in row.split()[1:]]
                  for row in (data / "trajectory.xyz").read_text().splitlines()
                  if len(row.split()) == 4]
        assert len(points) == 24 * (sites + 1)
        assert max(hypot(*p) for p in points) < 100.000001
        if mode == "bound":
            delta = 96 if sites == 2 else 83
            shifted = [[x, y, z + delta] for x, y, z in points]
        if mode == "bounce":
            first = (3 if sites == 2 else 2) * 2 * (sites + 1)
            assert all(dist(a, b) < 2e-6 for a, b in zip(shifted[:first], points[:first]))
            assert max(hypot(*p) for p in shifted[first:first+2*(sites+1)]) > 100
            assert dist(shifted[first], points[first]) > 0.1
            if sites == 7:
                assert max(hypot(*p) for p in shifted[::8]) < 100
