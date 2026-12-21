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
        component(tab, 2, "B", "U" if kind in ("convert", "coupled", "reverse") else "")
        component(tab, 4, "A")
        component(tab, 6, "B", "P" if kind in ("convert", "reverse") else "")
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
    fill(tab, 10, "" if macro or (kind == "convert" and len(values) > 7) else "99.15", 3)
    fill(tab, 11, "1" if macro else "")
    fill(tab, 11, "10" if macro else "", 3)
    fill(tab, 12, {"source": "5", "switch": "1000000", "child": "100000"}.get(kind, "300000"))
    fill(tab, 14, label, 3)
    fill(tab, 15, "change" if kind == "coupled" else "")
    fill(tab, 15, "1000" if kind == "coupled" else "", 3)
    button(tab).invoke()


def exercise(root):
    root.report_callback_exception = lambda typ, value, tb: errors.append(str(value))
    tabs, = [w for w in root.winfo_children() if isinstance(w, ttk.Notebook)]
    parameters, boundaries, mol, rxn = [tabs.nametowidget(t) for t in tabs.tabs()]
    root.update_idletasks()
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
        if case == "contact":
            molecule(mol, "A", 1)
            molecule(mol, "B", 1)
        elif case == "switch":
            molecule(mol, "B", 12, ", U~P", "1 (s~U)")
        else:
            molecule(mol, "A", 12)
            if case not in ("sink", "source"):
                if case in ("coupled", "all"):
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
        elif case == "coupled":
            reaction(rxn, "coupled")
            reaction(rxn, "switch", "change")
        elif case == "contact":
            reaction(rxn, "bind")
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


def compare_model(case, accepted):
    """Record each reference outcome separately from the native split."""
    args = ["-f", "parms.inp", "-s", "207"]
    if case == "contact":
        fixture = base / "source/rust/tests/fixtures/pair/contact.txt"
        Path("initial.txt").write_text(fixture.read_text().replace("COM    R", "COM    B"))
        args = ["-f", "parms.inp", "-s", "1", "-c", "initial.txt"]
    with open("cpp.log", "w") as f:
        cpp = subprocess.run([base/"cpp", *args], stdout=f, stderr=f, timeout=30)
    if not accepted:
        comparisons.append([case, cpp.returncode, "unavailable", "-", "-", "-"])
        return
    with open("rust.log", "w") as f:
        for label, options in [("full", args), ("first", args+["--until", "4"]),
                               ("last", ["-f", "parms.inp", "-r", "first/restart.rsdat"])]:
            result = subprocess.run([binary/"nerdss-rs", *options, "--out", label],
                                    stdout=f, stderr=f, timeout=30)
            if result.returncode:
                comparisons.append([case, cpp.returncode, "failed-"+label, "-", "-", "-"])
                return
    for name in ("restart.rsdat", "final_coords.xyz"):
        assert (Path("full")/name).read_bytes() == (Path("last")/name).read_bytes()
    same = []
    for name in ("copy_numbers_time.dat", "trajectory.xyz", "transition_matrix_time.dat"):
        expected = Path("DATA")/name
        if not expected.exists():
            same.append("missing")
            continue
        rust = (Path("full")/name).read_bytes()
        original = expected.read_bytes()
        repeat = original[len(rust):]
        # C++ issue #8 adds one copy of the final observation.
        if original == rust:
            same.append("same")
        elif original.startswith(rust) and repeat and rust.endswith(repeat):
            same.append("repeat")
        else:
            same.append("different")
    comparisons.append([case, cpp.returncode, "same", *same])


cases = ["selectors", "all", "source", "sink", "switch", "bind", "macro", "coupled", "child"]
if mode != "baseline":
    cases.append("contact")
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
    models.append([case, run.returncode, run.stderr.strip().replace("\n", " ")[:220]])
    if mode != "baseline":
        compare_model(case, run.returncode == 0)

table("forms.tsv", "case field actual expected", forms)
table("models.tsv", "case exit message", models)
table("compare.tsv", "case cpp split counts trajectory transitions", comparisons)
if mode == "check":
    assert all(r[2] == r[3] for r in forms), [r for r in forms if r[2] != r[3]]
    assert all(r[1] == 0 for r in models), models
    assert all(r[2] == "same" for r in comparisons), comparisons
