"""Report residuals from the serial angular stages for the two-site probes."""
from math import dist, hypot
from pathlib import Path
import sys


def unit(v):
    norm = hypot(*v)
    return [x/norm for x in v]


def offset(a, b):
    return [x-y for x, y in zip(a, b)]


if __name__ == "__main__":
    run = Path(sys.argv[1])
    print("radius step stage residual_nm rod_to_normal_chord")
    for case in ("small", "large"):
        log = run / (case+"-cycle/angles.txt")
        stages = {}
        for row in log.read_text().splitlines():
            values = row.split()
            if len(values) != 14 or not values[0].isdecimal():
                continue
            step, stage = map(int, values[:2])
            if stage not in (3, 4):
                continue
            coords = list(map(float, values[2:]))
            center, site, pivot, partner = [coords[k:k+3] for k in range(0,12,3)]
            normal = unit(pivot)
            height = dist(partner, pivot)
            expected = [-height*x for x in normal]
            residual = dist(offset(partner, pivot), expected)
            tilt = dist(unit(offset(site, center)), normal)
            print(case, step, stage, f"{residual:.9g}", f"{tilt:.9g}")
            stages[step, stage] = residual
        assert len(stages) == 10
        if case == "large":
            # The first candidate rotation passes the serial component-wise
            # 1e-8 nm tolerance even though it increases the normal residual.
            assert stages[3, 3] < stages[3, 4] < 1e-8
