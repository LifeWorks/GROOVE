"""Append two-site competitors to a running three-type simulation."""
import csv
import os
import math
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root

spherical = os.getenv("SUITE") == "sphere_add"
reference = root / "sphere" if spherical else cpp
fixture = Path("rust/tests/fixtures/trimers")
templates = Path("sample_inputs/VALIDATE_SUITE/hetTrimer")


def run(mode, seed, copies):
    d = root / f"{mode}-{seed}-{copies}"
    d.mkdir()
    for name in "ABC":
        shutil.copy(templates / (name + ".mol"), d)
    text = (fixture / "shared-cycle.inp").read_text()
    text = text.replace("start parameters", "start parameters\n    RNGwrite = 1")
    if spherical:
        radius = 100 if copies == 1 else 25
        text = text.replace("WaterBox = [321.47, 321.47, 321.47]", f"isSphere = true\n    sphereR = {radius}")
    elif copies > 1:
        text = text.replace("321.47", "45.0")
    if mode == "held":
        text = text.replace("offRatekb = 1e9", "offRatekb = 0")
    if mode == "switch":
        with (d / "A.mol").open("a") as out:
            out.write("\nstate = a1~U~P\nstate = a2~U~P\n")
        text = text.replace("A : 1", "A : 1(a1~U,a2~U)")
        text = text.replace("A(a1)", "A(a1~U)").replace("A(a1!1)", "A(a1~U!1)")
    _, tail = text.split(" + B(b2) <-> ")
    rule = "A(a1) + B(b2) <-> " + tail
    if mode == "switch":
        rule = rule.replace("A(a1)", "A(a1~P)").replace("A(a1~U!1)", "A(a1~P!1)")
        text = text.replace("end reactions", "A(a1~U) -> A(a1~P)\n    rate = 1e6\nend reactions")
    (d / "model.inp").write_text(text)
    for kind in "DE":
        mol = (d / "B.mol").read_text().replace("Name = B", "Name = " + kind)
        (d / (kind + ".mol")).write_text(mol)
        add = f"start molecules\n {kind} : {copies}\nend molecules\nstart reactions\n"
        (d / (kind + ".inp")).write_text(add + rule.replace("B(", kind + "("))
    shutil.copy(fixture / "shared-both.txt", d / "coords")

    def invoke(name, command, where=d):
        with (where / (name + ".log")).open("w") as log:
            subprocess.run(command, cwd=where, stdout=log, stderr=log, check=True, timeout=45)

    model = ["-f", "model.inp"]
    start = ["-s", str(seed), "-c", "coords"]
    base = [rust, *model, "--serial-neighbors"]
    invoke("cpp", [reference, *model, *start])
    invoke("parent", [*base, *start, "--until", "1", "--out", "parent"])
    args = [*base, "-a", "D.inp", "-a", "E.inp"]
    native = ["-r", "parent/restart.rsdat"]
    invoke("rs", [*args, *native, "--out", "rs"])
    invoke("foreign", [*args, "--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng",
                       "RESTARTS/rng_state1", "--out", "foreign"])
    invoke("split", [*args, *native, "--until", "4", "--export-cpp", "--out", "split"])
    invoke("resume", [*args, "-r", "split/restart.rsdat", "--out", "resume"])
    back = d / "back"
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(d / "split" / name, back)
    invoke("return", [reference, "-r", "restart.dat", "-s", str(seed)], back)

    def counts(path):
        with (d / path / "copy_numbers_time.dat").open() as f:
            labels, *rows = csv.reader(f)
        assert len(labels) == (17 if mode == "switch" else 15)
        values = [tuple(map(int, r[1:])) for r in rows]
        for v in values:
            ac, ab, ad, ae = v[-4:]
            assert sum(v[-4:]) <= 1
            assert v[-7] + ad == v[-5] + ae == copies
            assert v[-10] + ac == v[-11] + ab == 1
            assert sum(v[:2 if mode == "switch" else 1]) + sum(v[-4:]) == 1
        return values
    if spherical:
        width = 3 * (3 + 2 * copies)
        xyz = (d / "rs/trajectory.xyz").read_text().splitlines()
        assert len(xyz) == (width + 2) * 10
        for start_at in range(0, len(xyz), width + 2):
            for line in xyz[start_at+2:start_at+2+width]:
                assert math.hypot(*map(float, line.split()[1:])) <= radius + 1e-6
    expected = counts("rs")
    assert len(expected) == 10
    def compare(path, first):
        values = counts(path)
        # Assemblies include the restart frame. C++ also repeats the final sample.
        if len(values) == 13 - first:
            assert values[-2] == values.pop()
        rng = back if path == "back/DATA" else d / path
        return [int(values == expected[first-2:]),
                int((d/path/"final_coords.xyz").read_bytes() == (d/"rs/final_coords.xyz").read_bytes()),
                int(all((d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                        (rng/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(first,11)))]
    trace = "".join(next((k for k, n in zip("CBDE", v[-4:]) if n), ".") for v in expected)
    same = (d/"rs/restart.rsdat").read_bytes() == (d/"resume/restart.rsdat").read_bytes()
    return [trace, int(same), *compare("foreign", 2), *compare("back/DATA", 5)]


with (root / ("sphere_add.tsv" if spherical else "body_add.tsv")).open("w") as table:
    w = csv.writer(table, delimiter="\t", lineterminator="\n")
    w.writerow("mode seed copies partners native in_counts in_xyz in_rng out_counts out_xyz out_rng".split())
    passed = 0
    for key in product(("held", "cycle", "switch"), (17, 123, 832, 1), (1, 12)):
        row = run(*key)
        print(*key, *row)
        w.writerow([*key, *row])
        table.flush()
        passed += all(row[1:])
    assert passed == 24, passed
