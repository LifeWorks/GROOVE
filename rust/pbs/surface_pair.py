"""Compare a small single-type surface network with serial controls."""
import os
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_pioneer/ffl"
    for name in ("parmsffl.inp", "p.mol", "f.mol"):
        if (folder / name).read_bytes() != (folder.parent / name).read_bytes():
            raise ValueError(f"input copies differ for {name}")
    short = (folder / "parmsffl.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        short, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", short)
        assert n == 1
    run_trace(run / "population", exe, short, 13, 10, templates=folder, sites=4)
    far = (90., 90., 90.)
    text = short.replace("f : 13", "f : 2")

    def two(case, model, a, b):
        coords = "".join(f"ATOM  {i:5d} COM    f {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (x, y, z) in enumerate((a, b), 1))
        run_trace(run / case, exe, model, 2, 10, coords, templates=folder, sites=4,
                  timeout=1680 if case == "planar" else 60)

    origin = (0., 0., 0.)
    two("far", text, origin, far)
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:12]

    def xyz(i):
        return tuple(map(float, rows[i].split()[1:]))

    if xyz(0) != origin or xyz(5) != far:
        raise ValueError("invalid starting positions")
    near = [a - b + v + (1.01 if k == 0 else 0.)
            for k, (a, b, v) in enumerate(zip(xyz(2), xyz(7), far))]
    two("near", text, origin, near)
    for case, off in (("contact", 0), ("cycle", 1000000000)):
        pair = text.replace("onRate3DMacro = 4", "onRate3Dka = 100000000")
        head, tail = pair.split("f(ff) +")
        pair = head + "f(ff) +" + tail.replace("offRateMacro = 10", f"offRatekb = {off}")
        two(case, pair, origin, near)
    for case, off in (("capture", 0), ("escape", 1000000000000000)):
        plane = text.replace("onRate3DMacro = 14", "onRate3Dka = 10000000")
        plane = plane.replace("offRateMacro = 10", f"offRatekb = {off}", 1)
        two(case, plane, (0., 0., -498.98), far)

    both = text.replace("onRate3DMacro = 14", "onRate3Dka = 10000000")
    both = both.replace("onRate3DMacro = 4", "onRate3Dka = 100000000")
    both = both.replace("offRateMacro = 10", "offRatekb = 0")
    low = (0., 0., -498.98)
    two("two", both, low, (90., 90., low[2]))
    bound = (run / "two/DATA/trajectory.xyz").read_text().splitlines()[14:24]
    first, second = [tuple(map(float, bound[i].split()[1:])) for i in (2, 7)]
    xy = [first[k] - second[k] + 90 - (1.01 if k == 0 else 0.) for k in range(2)]
    two("crowded", both, low, (xy[0]+2.02, xy[1], low[2]))
    both = both.replace("onRate3Dka = 100000000", "onRate3Dka = 300")
    two("soluble", both, (0., 0., -491.), (near[0], near[1], near[2]-491.))
    # GSL constructs the entire radial table for a single planar encounter.
    # Keep independent capture and bulk controls runnable without that cost.
    if os.environ.get("PLANAR") == "1":
        two("planar", both.replace("onRate3Dka = 300", "onRate3Dka = 1500"), low, (*xy, low[2]))


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
