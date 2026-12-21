"""Append rigid competitors with optional state changes to a running three-type simulation."""
import csv
import os
import math
from itertools import product
from pathlib import Path
import shutil
import subprocess
from site_switch import cpp, rust, root

suite = os.environ.get("SUITE", "body_add")
spherical = suite.endswith("sphere_add")
wide = suite.startswith("wide_")
reference = root / "sphere" if spherical else cpp
fixture = Path("rust/tests/fixtures/trimers")
templates = Path("sample_inputs/VALIDATE_SUITE/hetTrimer")


def run(mode, seed, copies):
    d = root / f"{mode}-{seed}-{copies}"
    d.mkdir()
    for name in "ABC":
        shutil.copy(templates / (name + ".mol"), d)
    if wide and mode == "cycle":
        c = d / "C.mol"
        c.write_text(c.read_text().replace("# bonds", "w 0.5 -0.25 1.0\n# bonds"))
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
        clause = rule.replace("B(", kind + "(")
        states = ""
        if wide:
            more = "" if kind == "D" else "i 0.2 0.3 0.4\nj 0.4 0.3 0.2\nk 0.1 0.3 0.4\n"
            extra = f"x 0.15 0.1 0.05\ny -0.1 0.2 -0.2\n{more}# bonds"
            mol = mol.replace("# bonds", extra) + "\nstate = x~U~P\nstate = y~U~P\n"
            states = "(x~U,y~P)"
            clause = clause.replace("b2)", "b2,x~P,y~P)").replace("b2!1)", "b2!1,x~P,y~P)")
            rate = "1e10" if kind == "D" else "1e6"
            change = f"{kind}(x~U) -> {kind}(x~P)\n    rate = {rate}\n"
            clause = clause.replace("end reactions", change + "end reactions")
        (d / (kind + ".mol")).write_text(mol)
        add = f"start molecules\n {kind} : {copies}{states}\nend molecules\nstart reactions\n"
        (d / (kind + ".inp")).write_text(add + clause)
    shutil.copy(fixture / "shared-both.txt", d / "coords")

    def invoke(name, command, where=d):
        with (where / (name + ".log")).open("w") as log:
            subprocess.run(command, cwd=where, stdout=log, stderr=log, check=True, timeout=45)

    model = ["-f", "model.inp"]
    start = ["-s", str(seed), "-c", "coords"]
    base = [rust, *model, "--serial-neighbors"]
    invoke("cpp", [reference, *model, *start])
    invoke("parent", [*base, *start, "--until", "1", "--out", "parent"])
    for path in ("DATA", "parent"):
        labels = (d/path/"copy_numbers_time.dat").read_text().splitlines()[0].split(",")
        assert ("C(w)" in labels) == (wide and mode == "cycle")
    args = [*base, "-a", "D.inp", "-a", "E.inp"]
    native = ["-r", "parent/restart.rsdat"]
    invoke("rs", [*args, *native, "--out", "rs"])
    invoke("foreign", [*args, "--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng",
                       "RESTARTS/rng_state1", "--out", "foreign"])
    invoke("split", [*args, *native, "--until", "4", "--export-cpp", "--out", "split"])
    invoke("resume", [*args, "-r", "split/restart.rsdat", "--out", "resume"])
    if wide:
        invoke("first", [*base, "-a", "D.inp", *native, "--until", "3", "--export-cpp", "--out", "first"])
        invoke("staged", [*args, "-r", "first/restart.rsdat", "--out", "staged"])
        invoke("staged_in", [*args, "--import-cpp", "first/restart.dat", "--cpp-rng",
                             "first/rng_state", "--out", "staged_in"])
        invoke("staged_cut", [*args, "-r", "first/restart.rsdat", "--until", "6", "--out", "staged_cut"])
        invoke("staged_resume", [*args, "-r", "staged_cut/restart.rsdat", "--out", "staged_resume"])
    back = d / "back"
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(d / "split" / name, back)
    invoke("return", [reference, "-r", "restart.dat", "-s", str(seed)], back)

    def counts(path):
        with (d / path / "copy_numbers_time.dat").open() as f:
            labels, *rows = csv.reader(f)
        assert len(labels) == 15 + 2*(mode == "switch") + wide*(11 + (mode == "cycle"))
        if path != "rs":
            with (d/"rs/copy_numbers_time.dat").open() as reference_counts:
                assert labels == next(csv.reader(reference_counts))
        values = [tuple(map(int, r[1:])) for r in rows]
        for v in values:
            ac, ab, ad, ae = v[-4:]
            assert sum(v[-4:]) <= 1
            row = dict(zip(labels[1:], v))
            assert row["D(b2)"] + ad == row["E(b2)"] + ae == copies
            assert row["C(c1)"] + ac == row["B(b2)"] + ab == 1
            if wide:
                for name in ("D", "E"):
                    assert row[f"{name}(x~U)"] + row[f"{name}(x~P)"] == row[f"{name}(y~P)"] == copies
                    assert row[f"{name}(y~U)"] == 0
            assert sum(v[:2 if mode == "switch" else 1]) + sum(v[-4:]) == 1
        return values
    if spherical:
        width = 9 + 6*copies + wide*(7*copies + (mode == "cycle"))
        xyz = (d / "rs/trajectory.xyz").read_text().splitlines()
        assert len(xyz) == (width + 2) * 10
        for start_at in range(0, len(xyz), width + 2):
            for line in xyz[start_at+2:start_at+2+width]:
                assert math.hypot(*map(float, line.split()[1:])) <= radius + 1e-6
    expected = counts("rs")
    assert len(expected) == 10
    def compare(path, first, control="rs", start_at=2):
        values = counts(path)
        # Assemblies include the restart frame. C++ also repeats the final sample.
        if len(values) == 13 - first:
            assert values[-2] == values.pop()
        rng = back if path == "back/DATA" else d / path
        baseline = expected if control == "rs" else counts(control)
        return [int(values == baseline[first-start_at:]),
                int((d/path/"final_coords.xyz").read_bytes() == (d/control/"final_coords.xyz").read_bytes()),
                int(all((d/control/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                        (rng/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(first,11)))]
    trace = "".join(next((k for k, n in zip("CBDE", v[-4:]) if n), ".") for v in expected)
    same = (d/"rs/restart.rsdat").read_bytes() == (d/"resume/restart.rsdat").read_bytes()
    checks = [trace, int(same), *compare("foreign", 2), *compare("back/DATA", 5)]
    if wide:
        # D turns on at the first step after insertion. E is stochastic.
        for path in ["rs", "staged"]:
            with (d/path/"copy_numbers_time.dat").open() as f:
                labels, *rows = csv.reader(f)
            active = [int(row[labels.index("D(x~P)")]) for row in rows]
            assert active == ([0] + [copies]*9 if path == "rs" else [copies]*8)
            assert int(rows[0][labels.index("E(x~U)")]) == copies
        checks.extend(compare("staged_in", 4, "staged", 4))
        checks.append(int((d/"staged/restart.rsdat").read_bytes() == (d/"staged_resume/restart.rsdat").read_bytes()))
        for a, b in [("rs", "foreign"), ("staged", "staged_in")]:
            checks.append(int((d/a/"transition_matrix_time.dat").read_bytes() == (d/b/"transition_matrix_time.dat").read_bytes()))
    return checks


with (root / (suite + ".tsv")).open("w") as table:
    w = csv.writer(table, delimiter="\t", lineterminator="\n")
    fields = "mode seed copies partners native in_counts in_xyz in_rng out_counts out_xyz out_rng"
    if wide:
        fields += " staged_counts staged_xyz staged_rng staged_native transition staged_transition"
    w.writerow(fields.split())
    passed = 0
    for key in product(("held", "cycle", "switch"), (17, 123, 832, 1), (1, 12)):
        row = run(*key)
        print(*key, *row)
        w.writerow([*key, *row])
        table.flush()
        passed += all(row[1:])
    assert passed == 24, passed
