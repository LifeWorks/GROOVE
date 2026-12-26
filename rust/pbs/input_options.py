"""Short original-parser controls. Preserve both failures and resolved output."""
import csv
import hashlib
import os
from pathlib import Path
import re
import shutil

from transfer_site import cpp, root, run, rust

fixtures = Path("rust/tests/fixtures")
sample = Path("sample_inputs/VALIDATE_SUITE/unimolecular_reverse")


def model(case, d):
    d.mkdir()
    coords = []
    path = sample
    source = sample / "uni_reverse.inp"
    if case == "sphere":
        source = fixtures / "free_sphere/free.inp"
    if case == "transit":
        path = fixtures / "compartment/transit"
        source = path / "model.inp"
        coords = ["-c", "initial.txt"]
    if case in ("pair", "overlap"):
        path = fixtures / "pair"
        source = path / "short.inp"
        coords = ["-c", "contact.txt"]
    for mol in path.glob("*.mol"):
        shutil.copy(mol, d)
    if coords:
        shutil.copy(path / coords[-1], d)
    text = source.read_text().replace("20000000", "21").replace("A:108", "A:12")
    if path == sample:
        text = text.replace(" = 10000000", " = 2").replace(" = 100000", " = 10")
        text = text.replace(" = 500", " = 10")
    if case == "defaults":
        text = re.sub(r"(?m)^ +(?:timeWrite|trajWrite|restartWrite) = .*\n", "", text)
        text = text.replace("checkPoint = 2", "checkPoint = -1\n    transitionWrite = -1")
    elif case == "aligned":
        text = text.replace("timeWrite = 10", "timeWrite = 4")
    elif case == "metadata":
        text = text.replace("start parameters", """start parameters
    name = model
    mass = 10
    numMolTypes = 1
    numTotalSpecies = 2
    numTotalComplex = 0""")
    elif case == "free":
        with (d / "A.mol").open("a") as f:
            print("\ncountTransition = true", file=f)
    elif case == "sphere":
        text = text.replace("    isSphere = true\n", "").replace("timeWrite = 1\n", "timeWrite = 4\n")
    elif case == "transit":
        text = text.replace("    hasCompartment = true\n", "")
    elif case == "pair":
        with (d / "A.mol").open("a") as f:
            print("\ncountTransition = true\ntransitionMatrixSize = 4", file=f)
    elif case == "overlap":
        for mol in d.glob("*.mol"):
            with mol.open("a") as f:
                print("\ncheckOverlap = true", file=f)
    else:
        raise ValueError(case)
    if "RNGwrite" not in text:
        text = text.replace("end parameters", "    RNGwrite = 1\nend parameters")
    (d / "model.inp").write_text(text)
    return ["-f", "model.inp", "-s", "123", *coords]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def exercise(case, table):
    d = root / case
    args = model(case, d)
    original = os.environ.get("ORIGINAL_JOB")
    if case == "aligned":
        original = os.environ.get("ALIGNED_JOB")
    if original:
        old = root.parent / (original + ".bcm11")
        assert digest(old / "cpp") == digest(cpp)
        for path in d.iterdir():
            assert digest(path) == digest(old / case / path.name)
        ref = old / case
        rc = int((ref / "cpp.exit").read_text())
    else:
        ref = d
        rc = run(d, "cpp", [cpp, *args])
        (d / "cpp.exit").write_text(str(rc) + "\n")
    rs = run(d, "rust", [rust, *args, "--out", "rs", "--export-cpp"])
    for solver, status, folder in (("cpp", rc, ref / "DATA"), ("rust", rs, d / "rs")):
        values = [case, solver, status]
        save = folder / "restart.dat"
        fields = dict(re.findall(r"^(\w+) = (.*)$", save.read_text()[:2400], re.M)) if save.exists() else {}
        values.extend(fields.get(k, "-") for k in keys)
        for name in files:
            p = folder / name
            values.append(digest(p) if p.is_file() else "-")
        table.writerow(values)
        print(*values[:3+len(keys)])
        if status:
            print((folder.parent / (solver + ".log")).read_text(errors="replace")[-260:])


keys = "timeWrite trajWrite restartWrite checkPoint transitionWrite implicitLipidsParams".split()
files = "copy_numbers_time.dat trajectory.xyz transition_matrix_time.dat".split()
if __name__ == "__main__":
    with (root / "options.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["case", "solver", "exit", *keys, *files])
        for case in ("defaults", "aligned", "sphere", "transit", "metadata", "pair", "free", "overlap"):
            exercise(case, writer)
