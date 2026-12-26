"""Distinguish post-join center checks from free-site collision sweeps."""
import csv
import os
from pathlib import Path
import shutil

from transfer_site import root, cpp, rust, run
from input_options import digest


def prepare(case):
    path = Path("rust/tests/fixtures/pair")
    d = root / case
    d.mkdir()
    opts = {
        "plain": "",
        "partner": "overlapSepLimit = 2.1",
        "system": "overlapSepLimit = 1.5",
        "motion": "scaleMaxDisplace = 0.000001",
    }
    for mol in path.glob("*.mol"):
        flags = "\ncountTransition = true\ntransitionMatrixSize = 4\n"
        if case != "motion":
            flags += "checkOverlap = true\n"
        (d / mol.name).write_text(mol.read_text() + flags)
    text = (path / "short.inp").read_text().replace("988.19", "1e9")
    text = text.replace("end parameters", f"    RNGwrite = 1\n    {opts[case]}\nend parameters")
    a, b = (path / "contact.txt").read_text().splitlines()
    xyz = [a, b.replace(" 1.000", " 1.002")]
    if case == "system":
        text = text.replace("A : 1", "A : 2")
        xyz = [a, a.replace("1 COM", "2 COM").replace("A     1", "A     2").replace("-1.000", "-2.000"),
               xyz[1].replace("2 COM", "3 COM").replace("R     2", "R     3")]
    (d / "model.inp").write_text(text)
    (d / "contact.txt").write_text("\n".join(xyz) + "\n")
    return d


def run_case(case, table):
    d = prepare(case)
    args = ["-f", "model.inp", "-s", "1", "-c", "contact.txt"]
    if parent := os.environ.get("ORIGINAL_JOB"):
        old = root.parent / (parent + ".bcm11")
        assert digest(old / "cpp") == digest(cpp)
        ref = old / case
        for p in d.iterdir():
            assert digest(p) == digest(ref / p.name)
        rc = int((ref / "cpp.exit").read_text())
    else:
        ref = d
        rc = run(d, "cpp", [cpp, *args])
        (d / "cpp.exit").write_text(str(rc) + "\n")
    rs = run(d, "rust", [rust, *args, "--out", "rs", "--export-cpp"])
    for solver, code, base in [("cpp", rc, ref), ("rust", rs, d / "rs")]:
        for step in (1, 10):
            path = base / f"RESTARTS/restart{step}.dat"
            row = [case, solver, code, step]
            if path.exists():
                text = path.read_text().split("#counterArrays.NLoops .nCancels")[1]
                row.extend(text.strip().splitlines()[0].split())
                folder = base / "DATA" if solver == "cpp" else base
                row.extend([digest(folder / p) for p in ("final_coords.xyz", "rng_state")])
            else:
                row.extend(["-"] * 11)
            print(*row[:13])
            table.writerow(row)
        if code:
            print((base.parent / "rust.log" if solver=="rust" else base / "cpp.log").read_text()[-200:])


with (root / "limits.tsv").open("w") as out:
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow("case engine exit step loops partner system plane bulk mixed span formed bins final_xyz rng".split())
    for name in ("plain", "partner", "system", "motion"):
        run_case(name, writer)
