"""Run both sides of a serial restart with an added template in isolation."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

from point_reference import run_trace

source = Path(__file__).resolve().parents[2] / "sample_inputs/testAdd/box"
cases = ("free", "population", "occupied")


def prepare(case):
    base = (source / "parms.inp").read_text()
    extra = (source / "add.inp").read_text()
    copies = 100 if case == "population" else 1
    coords = None
    for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10).items():
        base, n = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", base)
        assert n == 1
    base = base.replace("start parameters", "start parameters\n    checkPoint = 1")
    base = base.replace("A : 100", f"A : {copies}")
    extra = extra.replace("B : 100", f"B : {copies}").replace("20000000", "21")
    if case == "occupied":
        base = base.replace("M : 3755", "M : 11900")
        base = re.sub(r"(?m)^ *onRate3DMacro *=.*$", "    onRate3Dka = 1e7", base)
        base = re.sub(r"(?m)^ *offRateMacro *=.*$", "    offRatekb = 0", base)
        coords = f"ATOM  {1:5} COM    A  {1:4}    {0.079:8.3f}{0.057:8.3f}{-374.972:8.3f}\n"
    def clean(text):
        return "\n".join(row.rstrip() for row in text.splitlines()).strip()+"\n"
    return clean(base), clean(extra), copies, coords


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    failures = []
    for case in cases:
        base, extra, copies, coords = prepare(case)
        before = run / (case + "-before")
        after = run / (case + "-after")
        run_trace(before, exe, base, copies, 10, coords, templates=source, sites=2)
        after.mkdir()
        for file in [*source.glob("*.mol"), before / "DATA/restart.dat", before / "DATA/rng_state"]:
            shutil.copy(file, after)
        (after / "add.inp").write_text(extra)
        with (after / "cpp.log").open("w") as log:
            result = subprocess.run([exe, "-r", "restart.dat", "-a", "add.inp", "-s", "123"],
                                    cwd=after, stdout=log, stderr=subprocess.STDOUT, timeout=40)
        print(case, result.returncode, flush=True)
        if result.returncode or not (after / "DATA/trajectory.xyz").exists():
            failures.append(case)
    if failures:
        raise SystemExit(f"serial add failed for {failures}")
