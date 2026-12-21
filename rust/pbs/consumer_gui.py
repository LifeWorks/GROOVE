"""Drive the actual Tk controls under Xvfb. Keep both generated models unchanged."""
import csv
import os
from pathlib import Path
import subprocess
import sys
import tkinter as tk
from tkinter import messagebox, ttk
import gui

root_dir = Path.cwd()
bin_dir = Path(sys.argv[1]).resolve()
events = []
errors = []
messagebox.showerror = lambda title, msg: errors.append(msg)
messagebox.showinfo = lambda title, msg: events.append(title)


def exercise(root):
    root.report_callback_exception = lambda typ, value, tb: errors.append(str(value))
    tabs, = [w for w in root.winfo_children() if isinstance(w, ttk.Notebook)]
    parameters, boundaries, molecules, *_ = [tabs.nametowidget(t) for t in tabs.tabs()]

    def fill(tab, row, value):
        entry, = tab.grid_slaves(row=row, column=1)
        entry.delete(0, tk.END)
        entry.insert(0, value)

    add, = [w for w in molecules.winfo_children() if isinstance(w, tk.Button)]
    export, = [w for w in root.winfo_children() if isinstance(w, tk.Button)]
    items, = [w for w in molecules.winfo_children() if isinstance(w, tk.Listbox)]
    fill(parameters, 0, "11")
    fill(parameters, 2, "1")
    fill(parameters, 3, "1")
    fill(parameters, 5, "5")
    fill(molecules, 0, "A")
    fill(molecules, 1, "12")
    fill(molecules, 5, "16")
    fill(molecules, 10, "s: 0 0 0")
    fill(molecules, 11, "com s")
    if case == "first":
        fill(molecules, 6, "True")
    if case == "sphere":
        fill(boundaries, 0, "True")
    add.invoke()
    assert not errors and events == ["Molecule Added"], (errors, events)
    if case == "box":
        choices = [w for w in tabs.winfo_children()[3].winfo_children()
                   if isinstance(w, ttk.Combobox)]
        before = [w["values"] for w in choices]
        assert ("A",) in before
        fill(molecules, 0, "Late")
        fill(molecules, 6, "True")
        add.invoke()
        assert errors == ["Please add the implicit lipid before other mols."], errors
        errors.clear()
        assert not Path("Late.mol").exists() and items.size() == 1
        assert [w["values"] for w in choices] == before
    export.invoke()
    assert not errors and events == ["Molecule Added", "File Generated"], (errors, events)
    root.destroy()


with (root_dir / "gui.tsv").open("w") as table:
    writer = csv.writer(table, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "molecules", "step", "pdb_atoms", "split"])
    comparisons = []
    for case in ("box", "sphere", "first"):
        folder = root_dir / case
        folder.mkdir()
        os.chdir(folder)
        events.clear()
        tk.Tk.mainloop = exercise
        gui.gui()
        text = Path("parms.inp").read_text()
        mol = Path("A.mol").read_text()
        assert "A : 12" in text and "Late" not in text
        assert ("isSphere = true" in text) == (case == "sphere")
        assert ("isImplicitLipid = true" in mol) == (case == "first")
        assert "Dr = [0.1,0.1,0.1]" in mol
        if case == "first":
            writer.writerow([case, 12, "-", "-", "export-only"])
            continue
        for name, args in [("full", ["-s", "207"]), ("prefix", ["-s", "207", "--until", "4"]),
                           ("suffix", ["-r", "prefix/restart.rsdat"])]:
            subprocess.run([bin_dir/"nerdss-rs", "-f", "parms.inp", *args, "--out", name], check=True)
        for path in ("final_coords.xyz", "restart.rsdat"):
            assert (Path("full")/path).read_bytes() == (Path("suffix")/path).read_bytes()
        result = subprocess.check_output([bin_dir/"nerdss-data", "xyz-pdb", "--model", "parms.inp",
                                          "--step", "10", "full/trajectory.xyz"], text=True)
        atoms = sum(line.startswith("ATOM") for line in result.splitlines())
        assert atoms == 24, atoms
        writer.writerow([case, 12, 10, atoms, "same"])
        table = Path("full/transition_matrix_time.dat").read_text()
        assert table.count("transition matrix for each mol type:") == 3
        assert table.count("size of the cluster:") == 48
        # Only the box has a completed reference run for these GUI settings.
        if case != "box":
            continue
        with open("cpp.log", "w") as log:
            subprocess.run([root_dir/"cpp", "-f", "parms.inp", "-s", "207"],
                           stdout=log, stderr=log, timeout=30, check=True)
        for name in ("transition_matrix_time.dat", "copy_numbers_time.dat", "trajectory.xyz"):
            rust = (Path("full")/name).read_text()
            cpp = (Path("DATA")/name).read_text()
            # Issue #8. Verify the exact extra observation, including blank rows.
            width = {"transition_matrix_time.dat": 53, "copy_numbers_time.dat": 1,
                     "trajectory.xyz": 26}[name]
            last = "".join(rust.splitlines(keepends=True)[-width:])
            assert cpp == rust + last, name
            comparisons.append([case, name, len(rust.splitlines()), len(cpp.splitlines()),
                                width, int(cpp[:-len(last)] == rust)])

with (root_dir/"comparison.tsv").open("w") as table:
    writer = csv.writer(table, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "file", "rust_lines", "cpp_lines", "duplicate_rows", "identical_before_repeat"])
    writer.writerows(comparisons)
