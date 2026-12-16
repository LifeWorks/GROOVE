"""Check equivalent array spellings with the stock serial executable."""
from pathlib import Path
import re
import subprocess
import sys


def run_cases(work, executable):
    suite = Path("sample_inputs/VALIDATE_SUITE")
    cases = [
        ("unimolecular_reverse", "uni_reverse.inp", None),
        ("pair", "short.inp", None),
        ("hexamer", "parms_phex.inp", "hex"),
        ("implicit_lipid", "parms.inp", "B"),
        ("sphere", "parms_sphere.inp", "A"),
    ]
    for name, filename, reduced in cases:
        source = Path("rust/tests/fixtures/pair") if name == "pair" else suite / name
        root = work / name
        model = (source / filename).read_text()
        # Short controls with nonzero intervals and one GSL state per step.
        model = re.sub(r"(?im)^\s*(nItr|checkPoint|timeWrite|trajWrite|restartWrite|transitionWrite|RNGwrite)\s*=.*$", "", model)
        model = model.replace("start parameters", """start parameters
    nItr = 11
    checkPoint = 1
    timeWrite = 1
    trajWrite = 1
    restartWrite = 10
    RNGwrite = true""")
        if "nItr = 11" not in model:
            raise ValueError(f"missing parameter block for {name}")
        if reduced:
            model, changed = re.subn(rf"(?m)^\s*{reduced}\s*:\s*\d+", f"\n    {reduced} : 3", model)
            if changed != 1:
                raise ValueError(f"unexpected population block for {name}")
        files = {p.name: p.read_text() for p in source.glob("*.mol")}
        files["short.inp"] = model
        for variant in ("original", "alternate"):
            folder = root / variant
            folder.mkdir(parents=True)
            for path, raw in files.items():
                if variant == "alternate":
                    raw = raw.replace("[", "(").replace("]", ")").replace("M_PI", "pI")
                (folder / path).write_text(raw)
            with (folder / "serial.log").open("w") as log:
                subprocess.run([executable, "-f", "short.inp", "-s", "123"], cwd=folder,
                               stdout=log, stderr=subprocess.STDOUT, timeout=40, check=True)
        outputs = ["DATA/trajectory.xyz", "DATA/copy_numbers_time.dat"]
        outputs.extend(f"RESTARTS/rng_state{i}" for i in range(1, 11))
        for path in outputs:
            a = (root / "original" / path).read_bytes()
            b = (root / "alternate" / path).read_bytes()
            if not a or a != b:
                raise ValueError(f"{name} changed {path}")
        print("verified", name, flush=True)


if __name__ == "__main__":
    run_cases(*map(Path, sys.argv[1:]))
