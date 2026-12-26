"""Export through Tk callbacks and pass untouched inputs to the model readers."""
import csv
import math
import os
from pathlib import Path
import subprocess
import sys
import tkinter as tk
from tkinter import messagebox, ttk

import gui

base = Path.cwd()
binary = Path(sys.argv[1]).resolve()
mode = sys.argv[2]
assert mode in ("check", "baseline", "probe")
events, errors = [], []
messagebox.showerror = lambda title, msg: errors.append(msg)
messagebox.showinfo = lambda title, msg: events.append(title)
types = ["bind", "source", "sink", "coupled", "child", "convert", "switch"]
forms = []
models = []
comparisons = []
frames = []
close_pair = {"contact", "release", "homo", "convert", "reverse"}


def field(tab, row, column=1):
    widget, = tab.grid_slaves(row=row, column=column)
    return widget


def fill(tab, row, value, column=1):
    w = field(tab, row, column)
    if isinstance(w, ttk.Combobox):
        w.set(value)
        w.event_generate("<<ComboboxSelected>>")
    else:
        w.delete(0, tk.END)
        w.insert(0, str(value))


def button(tab):
    b, = [w for w in tab.winfo_children() if isinstance(w, tk.Button)]
    return b


def molecule(tab, name, count, states="", initial="", offset="0 0 0"):
    for row, value in [(0, name), (1, count), (5, 16), (10, "s: "+offset+states),
                       (11, "com s"), (12, initial)]:
        fill(tab, row, value)
    button(tab).invoke()


def component(tab, row, name, state=""):
    fill(tab, row, name)
    fill(tab, row, "s", 3)
    fill(tab, row+1, state, 3 if row == 4 else 1)


def reaction(tab, kind, label="", geometry="points", macro=False):
    if kind == "switch":
        component(tab, 0, "B", "U")
        component(tab, 4, "B", "P")
    else:
        component(tab, 0, "A")
        component(tab, 2, "A" if case == "homo" else "B",
                  "U" if kind in ("convert", "coupled", "reverse") else "")
        component(tab, 4, "A")
        component(tab, 6, "A" if case == "homo" else "B", "P" if kind in ("convert", "reverse") else "")
    values = field(tab, 17)["values"]
    fill(tab, 17, values[7 if kind == "reverse" else types.index(kind)])
    points = {
        "points": ("[0,0,0]", "[0,0,0]", "[2,0,0]", "[2,0,0]"),
        "first": ("[0,0,0]", "[0,1,0]", "[2,1,0]", "[2,1,0]"),
        "second": ("[2,1,0]", "[2,1,0]", "[0,0,0]", "[0,1,0]"),
        "both": ("[0,0,0]", "[0,1,0]", "[2,1,1]", "[2,1,0]"),
    }[geometry]
    for (row, column), p in zip(((8, 1), (8, 3), (9, 1), (9, 3)), points):
        fill(tab, row, p, column)
    fill(tab, 10, "" if macro else "988.19")
    off = "1000000000" if case == "release" else "99.15"
    fill(tab, 10, "" if macro or (kind == "convert" and len(values) > 7) else off, 3)
    fill(tab, 11, "1" if macro else "")
    fill(tab, 11, "10" if macro else "", 3)
    birth_rate = "1000000" if case == "parent" else "100000"
    fill(tab, 12, {"source": "5", "switch": "1000000", "child": birth_rate}.get(kind, "300000"))
    fill(tab, 14, label, 3)
    fill(tab, 15, "change" if kind == "coupled" else "")
    fill(tab, 15, "1000" if kind == "coupled" else "", 3)
    button(tab).invoke()


def exercise(root):
    root.report_callback_exception = lambda typ, value, tb: errors.append(str(value))
    tabs, = [w for w in root.winfo_children() if isinstance(w, ttk.Notebook)]
    parameters, boundaries, mol, rxn = [tabs.nametowidget(t) for t in tabs.tabs()]
    root.update_idletasks()
    selected = case.removeprefix("labeled-")
    for row, value in [(0, 11), (2, 1), (3, 1), (5, 5)]:
        fill(parameters, row, value)
    if case == "selectors":
        molecule(mol, "A", 2, ", X~Y", "1 (s~X)")
        molecule(mol, "B", 3, ", U~P", "0.5 (s~U), 0.5 (s~P)")
        for row in (0, 2, 4, 6):
            component(rxn, row, "A", "Y")
            state = field(rxn, row+1, 3 if row == 4 else 1)
            forms.append([case, "A"+str(row), " ".join(state["values"]), "X Y"])
            fill(rxn, row, "B")
            forms.append([case, "clear"+str(row), state.get(), ""])
            fill(rxn, row, "s", 3)
            forms.append([case, "B"+str(row), " ".join(state["values"]), "U P"])
        button(rxn).invoke()
        forms.append([case, "empty", str(len(errors)), "1"])
        errors.clear()
        fill(rxn, 17, "no such option")
        button(rxn).invoke()
        forms.append([case, "unknown", str(len(errors)), "1"])
        errors.clear()
        if mode != "baseline":
            for tag, fractions in (("negative", "-0.5 (s~U), 1.5 (s~P)"),
                                   ("missing", "0.5 (s~U)"), ("bad", "not a fraction")):
                molecule(mol, "Bad", 5, ", U~P", fractions)
                forms.append([case, tag, str(len(errors)), "1"])
                assert not Path("Bad.mol").exists() and "Bad" not in field(rxn, 0)["values"]
                errors.clear()
            molecule(mol, "C", 10, ", U~P", "0.3 (s~U), 0.7 (s~P)")
            reaction(rxn, "switch")
    else:
        if case == "homo":
            molecule(mol, "A", 2)
        elif case in ("convert", "reverse"):
            molecule(mol, "A", 1)
            molecule(mol, "B", 1, ", U~P", "1 (s~U)")
        elif case in close_pair:
            molecule(mol, "A", 1)
            molecule(mol, "B", 1)
        elif selected == "switch":
            molecule(mol, "B", 12, ", U~P", "1 (s~U)")
        else:
            molecule(mol, "A", 12)
            if selected not in ("sink", "source"):
                if selected in ("coupled", "all"):
                    molecule(mol, "B", 4, ", U~P", "1 (s~U)")
                else:
                    molecule(mol, "B", 4)
        if case == "all":
            for kind in types:
                reaction(rxn, kind, kind)
                reaction(rxn, kind)
            for tag in ("first", "second", "both"):
                reaction(rxn, "bind", geometry=tag)
            if len(field(rxn, 17)["values"]) > 7:
                reaction(rxn, "reverse")
        elif selected == "coupled":
            reaction(rxn, "coupled", "custom" if case.startswith("labeled-") else "")
            reaction(rxn, "switch", "change")
        elif case in ("contact", "release", "homo"):
            reaction(rxn, "bind")
        elif case == "parent":
            reaction(rxn, "child")
        elif case.startswith("labeled-"):
            reaction(rxn, selected, "custom")
        elif case == "child":
            reaction(rxn, "bind")
            reaction(rxn, "child")
        else:
            reaction(rxn, "bind" if case == "macro" else case, macro=case == "macro")
    button(root).invoke()
    root.destroy()


def table(name, header, data):
    with (base/name).open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(header.split())
        out.writerows(data)


def coordinates(data):
    """Find frame markers independently of C++ legacy counts (#7)."""
    lines = data.splitlines(keepends=True)
    starts = [i-1 for i, line in enumerate(lines) if line.startswith(b"iteration: ")]
    assert starts[0] == 0
    return [(int(lines[a]), int(lines[a+1].split()[1]), lines[a+2:b], b"".join(lines[a:b]))
            for a, b in zip(starts, starts[1:]+[len(lines)])]


def compare_trajectory(case, original, rust):
    expected, actual = coordinates(original), coordinates(rust)
    if [x[1] for x in actual] != list(range(11)) or len(expected) != 12 or expected[-1] != expected[-2]:
        return "different-schedule"
    header, reordered, different = [], [], []
    for (n, i, left, _), (m, j, right, _) in zip(expected, actual):
        assert i == j and m == len(right)
        if n != len(left):
            header.append((i, n-len(left)))
        if sorted(left) != sorted(right):
            different.append(i)
        elif left != right:
            reordered.append(i)
    pdb = subprocess.check_output([binary/"nerdss-data", "xyz-pdb", "--model", "parms.inp",
                                   "--step", "10", "full/trajectory.xyz"], timeout=10)
    atoms = sum(line.startswith(b"ATOM") for line in pdb.splitlines())
    assert atoms == actual[-1][0]
    fmt = lambda rows: ",".join(map(str, rows)) or "-"
    frames.append([case, len(actual), fmt(header), fmt(reordered), fmt(different), atoms])
    if case in ("sink", "labeled-sink"):
        # #497 preserves the original scheduled order, including step 8.
        # Only the two incorrect C++ lengths (#7) and the final repeat (#8)
        # are expected for this fixture. Keep every coordinate row ordered.
        if header == [(5, 2), (8, 2)] and not reordered and not different:
            return "legacy-7"
        return "different"
    if original == rust+actual[-1][-1]:
        return "repeat"
    return "different"


def compare_model(case, accepted):
    """Record each reference outcome separately from the native split."""
    args = ["-f", "parms.inp", "-s", "207"]
    if case in close_pair:
        fixture = base / "source/rust/tests/fixtures/pair/contact.txt"
        partner = "A" if case == "homo" else "B"
        Path("initial.txt").write_text(fixture.read_text().replace("COM    R", "COM    "+partner))
        args = ["-f", "parms.inp", "-s", "1", "-c", "initial.txt"]
    with open("cpp.log", "w") as f:
        cpp = subprocess.run([base/"cpp", *args], stdout=f, stderr=f, timeout=30)
    if not accepted:
        comparisons.append([case, cpp.returncode, "unavailable", "-", "-", "-", "-"])
        return
    with open("rust.log", "w") as f:
        for label, options in [("full", args), ("first", args+["--until", "4"]),
                               ("last", ["-f", "parms.inp", "-r", "first/restart.rsdat"])]:
            result = subprocess.run([binary/"nerdss-rs", *options, "--out", label],
                                    stdout=f, stderr=f, timeout=30)
            if result.returncode:
                comparisons.append([case, cpp.returncode, "failed-"+label, "-", "-", "-", "-"])
                return
    for name in ("restart.rsdat", "final_coords.xyz"):
        assert (Path("full")/name).read_bytes() == (Path("last")/name).read_bytes()
    same = []
    for name in ("copy_numbers_time.dat", "trajectory.xyz", "transition_matrix_time.dat", "final_coords.xyz"):
        expected = Path("DATA")/name
        if not expected.exists():
            same.append("missing")
            continue
        rust = (Path("full")/name).read_bytes()
        original = expected.read_bytes()
        # C++ issue #8 adds one copy of the final observation.
        if name == "trajectory.xyz":
            same.append(compare_trajectory(case, original, rust))
        elif name == "final_coords.xyz":
            same.append("same" if original == rust else "different")
        else:
            repeat = (rust[rust.rindex(b"time: "):] if name == "transition_matrix_time.dat"
                      else rust.splitlines(keepends=True)[-1])
            same.append("repeat" if original == rust+repeat else "different")
    comparisons.append([case, cpp.returncode, "same", *same])


cases = ["selectors", "all", "source", "sink", "switch", "bind", "macro", "coupled", "child"]
if mode != "baseline":
    cases.extend(["contact", "release", "homo", "parent"])
    cases.extend("labeled-"+kind for kind in types if kind != "convert")
if mode == "probe":
    cases.extend(["convert", "reverse"])
for case in cases:
    folder = base / ("model-" + case)
    folder.mkdir()
    os.chdir(folder)
    events.clear()
    errors.clear()
    tk.Tk.mainloop = exercise
    gui.gui()
    assert not errors and events[-1] == "File Generated", (case, errors, events)
    text = Path("parms.inp").read_text()
    if case == "selectors":
        line, = [s.strip() for s in text.splitlines() if "B :" in s]
        forms.append([case, "counts", line, "B : 2 (s~U),1 (s~P)"])
        if mode != "baseline":
            assert "C : 3 (s~U),7 (s~P)" in text and "Bad" not in text
            assert "B(s~U) -> B(s~P)" in text
        continue
    if case == "all":
        part = text.split("start reactions\n")[1].split("end reactions")[0]
        rules = [s.strip() for s in part.strip().split("\n\n")]
        forms.append([case, "count", len(rules), 18])
        for i, kind in enumerate(types):
            for j in (0, 1):
                block = rules[i*2+j].splitlines()
                labels = [s.strip() for s in block if "rxnl" in s.strip().lower()[:4]]
                forms.append([kind, f"label{j}", ",".join(labels), "" if j else "rxnLabel = "+kind])
                arrow = "<->" if "<->" in block[0] else "->"
                forms.append([kind, f"arrow{j}", arrow, "<->" if kind in ("bind", "coupled") else "->"])
        for i, expected in enumerate(["1 0", "0 1", "1 1"]):
            line, = [s for s in rules[14+i].splitlines() if "assocAngles" in s]
            angles = line.split("[")[1].split("]")[0].split(",")
            phi = [float(a) for a in angles[2:4]]
            assert all(math.isnan(a) or math.isclose(a, math.pi/2) for a in phi)
            forms.append([case, f"phi{i}", " ".join(str(int(math.isfinite(a))) for a in phi), expected])
        if mode != "baseline":
            assert all("coupledRxnLabel = change" in rules[j] for j in (6, 7))
            assert "offRatekb" not in rules[10] and "offRatekb" in rules[-1]
            assert "A(s) + B(s~U) <-> A(s) + B(s~P)" in rules[-1]
        continue
    run = subprocess.run([binary/"nerdss-rs", "-f", "parms.inp", "--check"], capture_output=True,
                         text=True, timeout=10)
    models.append([case, run.returncode, run.stderr.strip().replace("\n", " ")[:220] or "-"])
    if mode != "baseline":
        compare_model(case, run.returncode == 0)

table("forms.tsv", "case field actual expected pass", [r+[int(r[2] == r[3])] for r in forms])
table("models.tsv", "case exit message", models)
table("compare.tsv", "case cpp split counts trajectory transitions final", comparisons)
table("frames.tsv", "case frames header_errors reordered different pdb_atoms", frames)
if mode == "baseline":
    assert sum(r[2] != r[3] for r in forms) == 28
    assert len(models) == 7 and all(r[1] != 0 for r in models)
if mode == "check":
    assert all(r[2] == r[3] for r in forms), [r for r in forms if r[2] != r[3]]
    assert all(r[1] == 0 for r in models), models
    assert len(frames) == len(comparisons) == len(models)
    for name, *fields in comparisons:
        trajectory = "legacy-7" if name in ("sink", "labeled-sink") else "repeat"
        assert fields == [0, "same", "repeat", trajectory, "repeat", "same"], (name, fields)
