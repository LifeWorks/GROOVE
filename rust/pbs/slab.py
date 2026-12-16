"""Short serial controls for six-site bodies in a thin reflecting box."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/secretion_catalyzed_assembly/membrane"
    for variant in ("kd1", "kd10", "kd100", "kd500"):
        templates = folder / variant
        model = (templates / "parms.inp").read_text()
        for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                           ("restartWrite", 10), ("checkPoint", 1)]:
            model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
            assert n == 1
        if variant == "kd1":
            few = model.replace("s: 200", "s: 2")
            for case, height in [("far", 0.), ("wall", -3.)]:
                coords = "".join(f"ATOM  {i:5d} COM    s {i:5d}    {x:8.3f}{0.:8.3f}{height:8.3f}\n"
                                 for i, x in enumerate((-50., 50.), 1))
                run_trace(run / case, exe, few, 2, 10, coords, templates=templates, units=14)
        run_trace(run / variant, exe, model, 200, 10, templates=templates, units=1400)

    templates = folder / "kd1"
    few = (run / "far/short.inp").read_text()
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:16]
    points = [[float(v) for v in row.split()[1:]] for row in rows]
    for i, site in enumerate("abcd", 1):
        shift = [points[i][k] - points[0][k] - points[7+i][k] + points[7][k] for k in range(3)]
        shift[0] += 1.002
        coords = "".join(f"ATOM  {j:5d} COM    s {j:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for j, (x, y, z) in enumerate([[0., 0., 0.], shift], 1))
        rule = f"s({site}) +"
        prefix, tail = few.split(rule)
        tail = tail.replace("onRate3DMacro = 1", "onRate3Dka = 10000000", 1)
        for label, off in [("bound", 0), ("cycle", 1000000000)]:
            changed = prefix + rule + tail.replace("offRateMacro = 1", f"offRatekb = {off}", 1)
            run_trace(run / f"{site}_{label}", exe, changed, 2, 10, coords, templates=templates, units=14)

    # Find whether either free body reaches the plane in a ten-step run.
    changed = few.replace("onRate3DMacro = 1", "onRate3Dka = 10000000", 1)
    changed = changed.replace("offRateMacro = 0", "offRatekb = 0", 1)
    coords = (run / "wall/start.txt").read_text().replace("-3.000", "-9.000")
    run_trace(run / "capture", exe, changed, 2, 10, coords, templates=templates, units=14)


    for seed in range(1, 9):
        # The initial orientation depends on the seed. Use a height where both
        # arms fit for any orientation.
        start = (run / "wall/start.txt").read_text()
        run_trace(run / f"surface{seed}", exe, changed, 2, 10, start, seed=seed,
                  templates=templates, units=14)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
