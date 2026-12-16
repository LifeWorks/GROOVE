"""Exercise a collinear body with a second carrier binding site class."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_pioneer/fela"
    model = (folder / "parmsfela.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    run_trace(run / "population", exe, model, 100, 10, templates=folder, units=469)
    text = model.replace("f : 13", "f : 1").replace("e : 28", "e : 1").replace("ap2 : 59", "ap2 : 1")

    def three(case, inp, a, b, c):
        coords = "".join(f"ATOM  {i:5d} COM  {kind:>3} {i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x, y, z)) in enumerate(zip(("f", "e", "ap2"), (a, b, c)), 1))
        run_trace(run / case, exe, inp, 3, 10, coords, templates=folder, units=15)

    origin = (0., 0., 0.)
    far = (90., 90., 90.)
    away = (-90., -90., -90.)
    three("far", text, far, away, origin)
    rows = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:17]

    def xyz(i):
        return tuple(map(float, rows[i].split()[1:]))

    assert xyz(0) == far and xyz(5) == away and xyz(11) == origin
    cross = [a - b + v + (1.01 if k == 0 else 0.)
             for k, (a, b, v) in enumerate(zip(xyz(14), xyz(9), away))]
    three("near", text, far, cross, origin)
    for name, rule, centers in (("anchor", "ap2(m2muh) +", (far, away, (0., 0., -491.))),
                                ("bridge", "ap2(ae) +", (far, cross, origin))):
        for mode, off in (("bound", 0), ("cycle", 1000000000)):
            prefix, tail = text.split(rule)
            tail = tail.replace("onRate3DMacro = 0.333", "onRate3Dka = 10000000", 1)
            tail = tail.replace("offRateMacro = 1", f"offRatekb = {off}", 1)
            three(f"{name}_{mode}", prefix + rule + tail, *centers)

    # Force a release even after conversion to the intrinsic surface rate.
    bound = (run / "anchor_bound/short.inp").read_text()
    three("escape", bound.replace("offRatekb = 0\n", "offRatekb = 1e14\n"),
          far, away, (0., 0., -491.))
    both = bound.replace("onRate3DMacro = 14", "onRate3Dka = 10000000")
    both = both.replace("offRateMacro = 10", "offRatekb = 0", 1)
    three("shared", both, (90., 90., -498.98), away, (0., 0., -498.))
    both = both.replace("offRatekb = 0\n", "offRatekb = 1e14\n")
    three("shared_escape", both, (90., 90., -498.98), away, (0., 0., -498.))

    # Bind in solution and move the component into capture range.
    attached = bound.replace("onRate3DMacro = 0.333", "onRate3Dka = 10000000")
    attached = attached.replace("offRateMacro = 1\n", "offRatekb = 0\n")
    for dt, capacity in [(1, 10000), (2, 6000), (4, 4000)]:
        joined = attached.replace("timeStep = 1", f"timeStep = {dt}")
        joined = joined.replace("p : 10000", f"p : {capacity}")
        three(f"carry{dt}", joined, far, (cross[0], cross[1], cross[2]-480.), (0., 0., -480.))


    # Sweep the approach direction on the coordinate axes in a short probe.
    for axis, delta in enumerate([(-1.01, 0., 0.), (0., 1.01, 0.), (0., -1.01, 0.),
                                  (0., 0., 1.01), (0., 0., -1.01)]):
        for dt, capacity in [(1, 10000), (2, 6000), (4, 4000)]:
            joined = attached.replace("timeStep = 1", f"timeStep = {dt}")
            joined = joined.replace("p : 10000", f"p : {capacity}")
            offset = (cross[0]-1.01+delta[0], cross[1]+delta[1], cross[2]+delta[2]-479.)
            three(f"probe{axis}_{dt}", joined, far, offset, (0., 0., -479.))


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
