"""Differential checks across initial orientations of a mixed-width pair."""
from pathlib import Path
import subprocess
import sys

from compare_short import differences
from mixed_body import coordinates
from point_reference import run_trace


def compare(run, cpp, rust, trace):
    failures = []
    far = (110., 110., 110.)
    for seed in range(1, 13):
        folder = run / str(seed)
        folder.mkdir()
        for case in ("far", "contact", "cycle"):
            source = trace / case
            dest = folder / case
            center = far if case == "far" else close
            run_trace(dest, cpp, (source / "short.inp").read_text(), 2, 10,
                      coordinates(center), seed=seed, templates=source, units=11)
            if case == "far":
                rows = (dest / "DATA/trajectory.xyz").read_text().splitlines()[2:13]

                def xyz(i):
                    return tuple(map(float, rows[i].split()[1:]))

                if xyz(0) != (0., 0., 0.) or xyz(3) != far:
                    raise ValueError("inconsistent initial centers")
                close = [a - b + x + (1.002 if k == 0 else 0.)
                         for k, (a, b, x) in enumerate(zip(xyz(2), xyz(7), far))]
            with (dest / "rust.log").open("w") as log:
                status = subprocess.run([rust, "-f", "cpp.inp", "-s", str(seed), "-c", "start.txt",
                                         "--out", "rust"], cwd=dest, stdout=log,
                                        stderr=subprocess.STDOUT, timeout=20)
            if status.returncode:
                failures.append((seed, case, "execution"))
                continue
            for name, step in differences(dest, dest / "rust"):
                failures.append((seed, case, name, step))
    for mismatch in failures:
        print("mismatch", *mismatch)
    if failures:
        raise ValueError(f"{len(failures)} mismatched comparisons")
    print("verified 36 runs over 12 seeds")


if __name__ == "__main__":
    compare(*map(Path, sys.argv[1:]))
