"""Serial controls for independent particles with a spherical wall."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

from point_reference import root, run_trace


def prepare(case):
    source = "create_destroy" if case in ("source", "removal") else "unimolecular_reverse"
    model = (root / "rust/tests/fixtures" / source / "short.inp").read_text()
    templates = root / "sample_inputs/VALIDATE_SUITE" / source
    for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10, checkPoint=1).items():
        model, n = re.subn(rf"(?im)^ *{key} *=.*$", f"    {key} = {value}", model)
        assert n == 1
    radius = 100 if case in ("source", "removal") else 25
    model, n = re.subn(r"(?m)^ *waterBox *=.*$", f"    isSphere = true\n    sphereR = {radius}", model)
    assert n == 1
    coords = None
    if case in ("source", "removal"):
        model = model.replace("0.01   # M/s", "2   # M/s").replace("1000   # s-1", "0   # s-1")
        if case == "removal":
            model = model.replace("nItr = 11", "nItr = 7").replace("0   # s-1", "200000   # s-1")
    else:
        copies = 1 if case == "wall" else 12
        model = model.replace("A:108", f"A:{copies}")
        if case == "states":
            model = model.replace("20.12   #", "3000000   #").replace("10.   #", "5000000   #")
        if case == "wall":
            coords = f"ATOM  {1:5} COM    A  {1:4}    {14.999:8.3f}{20:8.3f}{0:8.3f}\n"
    return model, templates, coords


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for case in ("free", "wall", "states", "source", "removal"):
        work = run / case
        model, templates, coords = prepare(case)
        if case not in ("source", "removal"):
            run_trace(work, exe, model, 1 if coords else 12, 10, coords, templates=templates)
        else:
            work.mkdir()
            for mol in templates.glob("*.mol"):
                shutil.copy(mol, work)
            (work / "short.inp").write_text(model)
            (work / "cpp.inp").write_text(model.replace("start parameters", "start parameters\n    RNGwrite = true\n    transitionWrite = 1"))
            with (work / "cpp.log").open("w") as log:
                subprocess.run([exe, "-f", "cpp.inp", "-s", "123"], cwd=work,
                               stdout=log, stderr=subprocess.STDOUT, check=True, timeout=45)
