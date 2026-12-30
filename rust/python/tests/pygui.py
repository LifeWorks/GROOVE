"""Exercise packaged dialogs with a real display, process and trajectory."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
from unittest.mock import patch

import groove
from groove.__main__ import main

exe = Path(os.environ["GROOVE_TEST_EXECUTABLE"])
fixture = Path(os.environ["GROOVE_TEST_FIXTURE"])
directory = Path.cwd()


def tk_case():
    import tkinter as tk
    from tkinter import messagebox, ttk
    events, errors = [], []
    mainloop = tk.Tk.mainloop

    def enter(root):
        def click():
            try:
                tabs, = [w for w in root.winfo_children() if isinstance(w, ttk.Notebook)]
                tabs.select(2)
                page = root.nametowidget(tabs.select())
                for row, text in [(0, "A"), (1, "2"), (5, "10"), (10, "s: 1 0 0"), (11, "com s")]:
                    field, = page.grid_slaves(row=row, column=1)
                    field.delete(0, tk.END)
                    field.insert(0, text)
                page.grid_slaves(row=13)[0].invoke()
                items, = [w for w in page.winfo_children() if isinstance(w, tk.Listbox)]
                assert items.get(0) == "A : 2"
                next(w for w in root.winfo_children() if isinstance(w, tk.Button)).invoke()
            except Exception as error:
                errors.append(error)
            finally:
                root.destroy()

        root.after(120, click)
        mainloop(root)

    with patch.object(tk.Tk, "mainloop", enter), \
         patch.object(messagebox, "showinfo", lambda name, msg: events.append(name)), \
         patch.object(messagebox, "showerror", lambda name, msg: errors.append(msg)):
        project = main(["gui", "--tk", "--out", "tk files"])
    assert Path.cwd() == directory and project == directory / "tk files"
    assert not errors and events == ["Molecule Added", "File Generated"], (events, errors)
    assert "Dr = [0.1,0.1,0.1]" in (project / "A.mol").read_text()
    assert "A : 2" in (project / "parms.inp").read_text()
    assert groove.check_model(project / "parms.inp") == 999
    subprocess.run([exe, "check", project / "parms.inp"], check=True)
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}
    no_display = subprocess.run([exe, "gui", "--tk", "--out", "no display"], env=env,
                                capture_output=True, text=True)
    assert no_display.returncode != 0 and "No display available" in no_display.stderr
    assert not Path("no display").exists()
    print("PASS packaged Tk editor, default vector, generated files, validation and no-display diagnostic")


def qt_case(standalone=False):
    import numpy as np
    from PyQt6.QtWidgets import QApplication, QFileDialog, QLineEdit, QMessageBox
    from PyQt6.QtCore import QTimer
    from PyQt6.QtTest import QTest
    from groove import _qt as qt
    assert qt.INDEPENDENT == standalone
    if standalone:
        from importlib.util import find_spec
        from PyQt6.QtWidgets import QPlainTextEdit, QPushButton
        assert all(find_spec(mod) is None for mod in ("ionerdss", "scipy", "pandas"))
    source = Path("Qt input")
    source.mkdir()
    for name in ("model.inp", "A.mol", "coords.txt"):
        shutil.copyfile(fixture / name, source / name)
    model = source / "model.inp"
    coords = source / "coords.txt"
    args = ["gui", str(model), "--coordinates", str(coords), "--seed", "123"]
    if standalone:
        args[0] = "studio"
    app_exec = QApplication.exec
    errors = []
    exercised = []

    def wait(until, timeout=8):
        limit = time.monotonic() + timeout
        while not until() and time.monotonic() < limit:
            QTest.qWait(25)
        assert until(), errors

    def click(window):
        assert window.isVisible() and window.seed.text() == "123"
        assert Path(window.lineEditNERDSSExe.text()) == exe
        window.grab().save("window.png")
        if standalone:
            window.validate.click()
            assert "Last iteration 4" in window.statusbar.currentMessage()
            old_bytes = model.read_bytes()
            copy = source / "model copy.inp"

            def edit():
                dialog = QApplication.activeModalWidget()
                field = dialog.findChild(QPlainTextEdit)
                field.setPlainText(field.toPlainText().replace("nItr = 5", "nItr = 6"))
                save = next(b for b in dialog.findChildren(QPushButton) if "Save copy" in b.text())
                with patch.object(QFileDialog, "getSaveFileName", return_value=(str(copy), "")):
                    save.click()

            QTimer.singleShot(120, edit)
            window.preview.click()
            assert "Last iteration 5" in window.statusbar.currentMessage()
            assert model.read_bytes() == old_bytes and groove.check_model(copy) == 5
            with patch.object(QFileDialog, "getOpenFileName", return_value=(str(model), "")):
                window.open_input.click()
            assert window.lineEditInputsFolder.text() == str(model)
            print("PASS standalone model preview, checked separate edit and unchanged original")
        window.commandLinkButtonRunSimulation.click()
        wait(lambda: window.process is None)
        record = window.last_result
        assert record and record["status"] == "completed", (record, errors, window.last_error)
        assert record["seed"] == 123 and window.progressBar.value() == 100
        path = Path(record["directory"])
        assert path == Path(window.result_path.text())
        assert path.parent.parent == source.resolve()
        assert json.loads((path / "run.json").read_text()) == record
        subprocess.run([exe, "run", model, "-c", coords, "-s", "123", "--out", "direct"], check=True)
        for filename in ("copy_numbers_time.dat", "restart.rsdat", "PDB/4.pdb"):
            assert (path/"DATA"/filename).read_bytes() == (Path("direct")/filename).read_bytes()
        print("PASS Qt run, explicit stream, exact direct table, restart and frame")
        window.tabWidget.setCurrentWidget(window.tab)
        window.pushButtonPlotCopyNum.click()
        dialog = window.findChild(qt.ui.PlotCopyNum)
        assert dialog, errors
        dialog.listWidgetSpecies.setCurrentRow(0)
        dialog.radioButtonPlotSep.setChecked(True)
        dialog.pushButtonPlotSpecies.click()
        np.testing.assert_array_equal(dialog.widget.ax.lines[0].get_ydata(), [3, 2, 3, 2, 3])
        np.testing.assert_array_equal(dialog.widget.ax.lines[0].get_xdata(), [0, 3e-7, 6e-7, 9e-7, 1.2e-6])
        with patch.object(QFileDialog, "getSaveFileName", return_value=("species.csv", "")):
            dialog.pushButtonSaveSpecies.click()
        assert Path("species.csv").read_text().splitlines()[0] == "Time (s),A(c)"
        dialog.grab().save("copy.png")
        if standalone:
            dialog.listWidgetSpecies.item(1).setSelected(True)
            dialog.radioButtonPlotSum.setChecked(True)
            assert not dialog.pushButtonSaveSpecies.isEnabled()
            dialog.pushButtonPlotSpecies.click()
            np.testing.assert_array_equal(dialog.widget.ax.lines[0].get_ydata(),[6, 4, 6, 4, 6])
            with patch.object(QFileDialog, "getSaveFileName", return_value=("sum.csv", "")):
                dialog.pushButtonSaveSpecies.click()
            np.testing.assert_array_equal(np.loadtxt("sum.csv", delimiter=",",skiprows=1)[:,1],
                                          [6, 4, 6, 4, 6])
            with patch.object(QFileDialog, "getSaveFileName", return_value=("sum.png", "")):
                dialog.png.click()
            from PIL import Image
            with Image.open("sum.png") as chart:
                assert chart.width > 300 and len(set(chart.getdata())) > 30
            print("PASS standalone summed selection, CSV and PNG")
        dialog.close()
        window.pushButtonPlotComplex.click()
        histogram = window.findChild(qt.ui.PlotComplex)
        assert histogram and histogram.species == ["A"], errors
        histogram.species_num[0] = 2
        histogram.pushButtonPlotComplex.click()
        assert histogram.counts == [0, 1, 0, 1, 0] and len(histogram.time) == 5
        histogram.close()
        print("PASS interactive copy-number selection, exact times, CSV and dimer trace")
        late = directory / "late"
        late.mkdir()
        (late / "histogram_complexes_time.dat").write_text(
            "Time (s): 0\n2\tB: 1. A: 3.\n1\tA: 4.\nTime (s): 1\nTime (s): 2\n2\tAA: 3.\n")
        if not standalone:
            old = qt.ui.PlotComplex(window, str(late))
            assert old.species == ["A", "B"]
            print("Control #672", old.species)
            old.close()
        window.result_path.setText(str(late))
        window.pushButtonPlotComplex.click()
        dialog = next(w for w in window.findChildren(qt.ComplexView) if w.isVisible())
        assert dialog.species == ["A", "AA", "B"], dialog.species

        def select_late():
            chooser = QApplication.activeModalWidget()
            fields = chooser.findChildren(QLineEdit)
            fields[1].setText("3")
            chooser.accept()

        QTimer.singleShot(120, select_late)
        dialog.pushButtonPlotComplexStoi.click()
        dialog.pushButtonPlotComplex.click()
        assert dialog.counts == [0, 0, 2] and dialog.time == [0, 1, 2]
        with patch.object(QFileDialog, "getSaveFileName", return_value=("complex.csv", "")):
            dialog.pushButtonSaveComplex.click()
        np.testing.assert_array_equal(np.loadtxt("complex.csv", delimiter=",", skiprows=1),
                                      [[0, 0], [1, 0], [2, 2]])
        print("PASS #672 real late-species selector, empty frame, plot and saved CSV")
        dialog.close()
        window.result_path.setText(str(path))
        window.pushButtonVisualizeTraj.click()
        player = window.findChild(qt.Player)
        assert player and player.isVisible(), errors
        assert player.labelMovie.text() == "Step 0   •   0 µs"
        player.pushButtonPlay.click()
        wait(lambda: player.frame >= 1)
        player.pushButtonPause.click()
        n = player.frame
        assert not player.timer.isActive() and n < 4
        QTest.qWait(130)
        assert player.frame == n
        player.pushButtonPlay.click()
        wait(lambda: player.frame == 4 and not player.timer.isActive())
        assert player.labelMovie.text() == "Step 4   •   1.2 µs"
        original = (path/"DATA/PDB/4.pdb").read_text()
        positions = [r.split()[5:8] for r in original.splitlines() if r.startswith("ATOM")]
        np.testing.assert_array_equal(player.points.pos, np.asarray(positions, dtype=np.float32))
        assert player.points.pos.shape == (9, 3)
        player.grab().save("playback.png")
        player.pushButtonQuit.click()
        assert not player.isVisible()
        sparse = Path("gaps/PDB")
        sparse.mkdir(parents=True)
        for n in (10, 1, 3):
            shutil.copy(path/"DATA/PDB/0.pdb", sparse / f"{n}.pdb")
        gaps = qt.Player(window, groove.Trajectory(sparse.parent, model=model))
        assert [label for _, label in gaps.frames] == [
            "Step 1   •   0.3 µs", "Step 3   •   0.9 µs", "Step 10   •   3 µs"]
        gaps.close()
        print("PASS #669 Qt play, pause, resume, close, saved iterations and positions")
        # Fixed centers do not prescribe the randomly sampled site orientations.
        # Keep the observed rejection alongside the successful seed 123 control.
        assert Path(window.coords.text()) == coords
        window.seed.setText("4032960822")
        window.commandLinkButtonRunSimulation.click()
        wait(lambda: window.process is None)
        rejected = window.last_result
        assert rejected["seed"] == 4032960822 and rejected["status"] == "failed", rejected
        failed = Path(rejected["directory"])
        assert rejected["exit"] == 1 and "-c" in rejected["command"]
        assert json.loads((failed / "run.json").read_text()) == rejected
        assert "overlapping free sites in supplied coordinates" in (failed / rejected["log"]).read_text()
        print("PASS #719 preserved the supplied-center rejection and failed Qt receipt")

        # Follow the native desktop test. Let the solver place fresh streams,
        # then replay each recorded seed independently with the same deck.
        window.seed.clear()
        window.coords.clear()
        seeds = []
        for i in range(2):
            window.commandLinkButtonRunSimulation.click()
            wait(lambda: window.process is None)
            actual = window.last_result
            assert actual["status"] == "completed" and actual["seed"] > 0, actual
            run = Path(actual["directory"])
            assert run.parent.parent == source.resolve()
            assert json.loads((run / "run.json").read_text()) == actual
            assert "-c" not in actual["command"] and actual["effective_seed"] == actual["seed"]
            seeds.append(actual["seed"])
            replay = Path(f"direct-auto-{i}")
            subprocess.run([exe, "run", model, "-s", str(actual["seed"]), "--out", replay],
                           check=True)
            for filename in ("restart.rsdat", "copy_numbers_time.dat", "transition_matrix_time.dat",
                             "histogram_complexes_time.dat", "observables_time.dat", "PDB/4.pdb"):
                assert (run / "DATA" / filename).read_bytes() == (replay / filename).read_bytes(), filename
        assert len(set(seeds)) == 2
        print("PASS independent Qt seeds", seeds, "and exact CLI replay of six files per seed")
        assert Path.cwd() == directory
        if standalone:
            window.tabWidget.setCurrentWidget(window.Simulation)
            hold = directory / "hold"
            hold.write_text(f"#!{sys.executable}\nfrom pathlib import Path\nimport time\n"
                            "Path('awake').touch()\ntime.sleep(20)\n")
            hold.chmod(0o700)
            window.lineEditNERDSSExe.setText(str(hold))
            window.commandLinkButtonRunSimulation.click()
            wait(lambda: window.process is not None and (window.process.root / "1/awake").exists())
            window.close()
            assert window.isVisible() and window.process is not None
            window.commandLinkButtonKillSimulation.click()
            wait(lambda: window.process is None)
            assert window.last_result["status"] == "cancelled"
            assert "Cancelled" in window.plainTextEdit.toPlainText()
            assert not any(m == "ionerdss" or m.startswith("ionerdss.") for m in sys.modules)
            print("PASS standalone stop button, run receipt, close while running and provider absence")
        exercised.append(True)

    def enter():
        app = QApplication.instance()
        win, = [w for w in app.topLevelWidgets() if isinstance(w, qt.Window)]

        def exercise():
            try:
                click(win)
            except BaseException as error:
                errors.append(error)
            finally:
                if win.process is not None:
                    win.kill_simulation()
                    wait(lambda: win.process is None)
                win.close()
                app.quit()

        QTimer.singleShot(180, exercise)
        return app_exec()

    with patch.object(QApplication, "exec", staticmethod(enter)), \
         patch.object(QMessageBox, "warning", lambda parent, name, msg: errors.append(msg)):
        main(args)
    for problem in errors:
        if isinstance(problem, BaseException):
            raise problem
    assert not errors and exercised == [True], errors
    print("PASS application event loop and clean shutdown")


if __name__ == "__main__":
    {"tk": tk_case, "qt": qt_case, "studio": lambda: qt_case(True)}[sys.argv[1]]()
