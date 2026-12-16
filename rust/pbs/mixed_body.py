"""Short C++ comparisons for two rigid bodies of unequal site count."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def coordinates(center):
    return ("ATOM      1 COM  ap2     1       0.000   0.000   0.000\n"
            "ATOM      2 COM  clat    2    " + "".join(f"{v:8.3f}" for v in center) + "\n")


def probe(run, exe):
    folder = root / "sample_inputs/clathrin_invitro_invivo/curved_clathrin_solution"
    model = (folder / "parms.inp").read_text()
    for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, checkPoint=1, restartWrite=10).items():
        model, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", model)
        assert n == 1
    small = model.replace("ap2 : 472", "ap2 : 1").replace("clat : 192", "clat : 1")

    def two(case, text, center):
        run_trace(run / case, exe, text, 2, 10, coordinates(center), templates=folder, units=11)

    far = (110., 110., 110.)
    two("far", small, far)
    frame = (run / "far/DATA/trajectory.xyz").read_text().splitlines()[2:13]
    assert len(frame) == 11 and tuple(map(float, frame[3].split()[1:])) == far
    # Set the center separation so the two offset sites are just beyond contact.
    def position(i):
        return list(map(float, frame[i].split()[1:]))
    center = [a - b + x + (1.002 if k == 0 else 0.)
              for k, (a, b, x) in enumerate(zip(position(2), position(7), far))]
    two("near", small, center)
    contact = small.replace("0.00199", "1e7")
    two("contact", contact, center)
    two("default", contact.replace("clusterOverlapCheck = true", "clusterOverlapCheck = false"), center)
    for name in ["trajectory.xyz", "copy_numbers_time.dat", "rng_state", "bound_pair_time.dat"]:
        if (run / "contact/DATA" / name).read_bytes() != (run / "default/DATA" / name).read_bytes():
            raise ValueError(f"bulk sweep differs for {name}")
    two("cycle", contact.replace("offRatekb = 0.03", "offRatekb = 1e9"), center)
    run_trace(run / "population", exe, model, 664, 10, templates=folder, units=2952)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
