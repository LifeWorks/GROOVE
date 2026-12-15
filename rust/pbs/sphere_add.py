"""Try the serial sphere addition from the matching pre-add reference files."""
from pathlib import Path
import shutil
import subprocess
import sys

from sphere_rod import cases

run, exe, reference = (Path(arg).resolve() for arg in sys.argv[1:])
assert (reference / "job.log").read_text().splitlines()[-1] == "exit=0"
failures = []
for label, (directory, radius) in cases.items():
    for mode in ("free", "capture", "population"):
        name = label + "-" + mode
        before = reference / name
        after = run / name
        after.mkdir()
        for mol in directory.glob("*.mol"):
            assert mol.read_bytes() == (before / mol.name).read_bytes()
            shutil.copy(mol, after)
        for file in ("restart.dat", "rng_state"):
            shutil.copy(before / "DATA" / file, after)
        extra = (directory / "add.inp").read_text().replace("20000000", "21")
        if mode != "population":
            extra = extra.replace("B : 100", "B : 1")
        (after / "add.inp").write_text(extra)
        with (after / "cpp.log").open("w") as log:
            result = subprocess.run([exe, "-r", "restart.dat", "-a", "add.inp", "-s", "123"],
                                    cwd=after, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        print(name, result.returncode, flush=True)
        if result.returncode or not (after / "DATA/trajectory.xyz").exists():
            failures.append(name)
if failures:
    raise SystemExit(f"serial sphere add failed for {failures}")
