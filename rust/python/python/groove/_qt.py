"""Optional desktop controls for the existing inputs, Rust batch runner and plots."""
from __future__ import annotations

import json
import os
from pathlib import Path
import secrets
import subprocess
from tempfile import mkdtemp

from PyQt6.QtCore import QThread, QTimer
from PyQt6.QtWidgets import (QApplication, QDialog, QDialogButtonBox, QFileDialog, QFormLayout,
                             QLabel, QLineEdit, QMessageBox,
                             QPushButton, QVBoxLayout)
from PyQt6.QtGui import QVector3D
import numpy as np
import pyqtgraph.opengl as gl
from . import _native, compat

INDEPENDENT = not compat.installed()
if INDEPENDENT:
    from . import _widgets as ui
else:
    compat.reference()
    from ionerdss.nerdss_guis import nerdss as ui

from .nerdss_simulation import Simulation, resolve_nerdss_executable
from .nerdss_simulation.executable import install_archive
from .trajectory import Trajectory, _model


class Player(QDialog, ui.Ui_Form):
    """Use the chosen layout with timestamps from saved iteration numbers."""

    def __init__(self, parent, run):
        super().__init__(parent)
        self.setupUi(self)
        labels = run.timestamps()
        files = {int(p.stem): p for p in run.pdb.glob("*.pdb") if p.stem.isdecimal()}
        self.frames = [(files[n], f"Step {n}   •   {stamp} µs") for n, stamp in labels]
        self.glview = gl.GLViewWidget(self.openGLWidgetMovie)
        QVBoxLayout(self.openGLWidgetMovie).addWidget(self.glview)
        self.points = gl.GLScatterPlotItem()
        self.glview.addItem(self.points)
        self.timer = QTimer(self)
        self.timer.timeout.connect(self.advance)
        self.pushButtonPlay.clicked.connect(self.play)
        self.pushButtonPause.clicked.connect(self.timer.stop)
        self.pushButtonQuit.clicked.connect(self.close)
        self.finished.connect(lambda _: self.timer.stop())
        self.frame = 0
        self.display(0, fit=True)

    def display(self, i, fit=False):
        path, title = self.frames[i]
        # Simulator PDB snapshots use nm, including the interface positions.
        rows = _native.pdb_atoms(path)
        points = np.asarray([pos for _, _, pos in rows], dtype=np.float32)
        if not rows or not np.isfinite(points).all():
            raise ValueError(f"Expected GROOVE snapshot coordinates in {path}")
        colors = np.array([(0.15, 0.69, 0.93, 1) if site == "COM" else (1, 0.76, 0.28, 1)
                           for _, site, _ in rows], dtype=np.float32)
        self.points.setData(pos=points, color=colors, size=6)
        if fit:
            center = (points.max(0) + points.min(0)) / 2
            self.glview.setCameraPosition(pos=QVector3D(*map(float, center)),
                                          distance=max(10., float(np.ptp(points, axis=0).max()) * 2.2))
        self.labelMovie.setText(title)
        self.frame = i

    def play(self):
        if self.frame == len(self.frames) - 1:
            self.frame = -1
        self.timer.start(80)

    def advance(self):
        try:
            self.display(self.frame + 1)
        except (OSError, ValueError) as exc:
            self.timer.stop()
            QMessageBox.warning(self, "Cannot show this frame", str(exc))
        if self.frame >= len(self.frames) - 1:
            self.timer.stop()


class ComplexView(ui.PlotComplex):
    """Drive the existing plot and CSV controls from one complete Rust histogram."""

    def __init__(self, parent, path):
        # The external constructor reads only the first populated frame.
        QDialog.__init__(self, parent)
        self.setupUi(self)
        self.path = str(Path(path) / "histogram_complexes_time.dat")
        self.hist = _native.Histogram(self.path)
        self.time, labels, *_ = self.hist.data()
        self.species = sorted({key for label in labels for key in label})
        self.species_num = [0] * len(self.species)
        self.counts = None
        self.refresh()
        self.pushButtonPlotComplex.clicked.connect(self.plot_complex)
        self.pushButtonPlotComplexStoi.clicked.connect(self.plot_complex_stoi)
        self.pushButtonSaveComplex.clicked.connect(self.save_complex)

    def refresh(self):
        self.listWidgetComplex.clear()
        self.listWidgetComplex.addItems([f"{k}: {v}" for k, v in zip(self.species, self.species_num)])
        self.pushButtonSaveComplex.setEnabled(False)
        if INDEPENDENT:
            self.png.setEnabled(False)

    def plot_complex_stoi(self):
        dialog = QDialog(self)
        dialog.setWindowTitle("Stoichiometry")
        form = QFormLayout(dialog)
        entries = [QLineEdit(str(value)) for value in self.species_num]
        for key, field in zip(self.species, entries):
            form.addRow(key, field)
        actions = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok |
                                   QDialogButtonBox.StandardButton.Cancel)
        actions.accepted.connect(dialog.accept)
        actions.rejected.connect(dialog.reject)
        form.addRow(actions)
        if dialog.exec() == QDialog.DialogCode.Accepted:
            try:
                values = [int(field.text().strip() or "0") for field in entries]
                if not all(0 <= value < 2**64 for value in values):
                    raise ValueError
            except ValueError:
                QMessageBox.warning(self, "Stoichiometry", "Enter nonnegative integer counts.")
                return
            self.species_num = values
            self.refresh()

    def plot_complex(self):
        key = {k: v for k, v in zip(self.species, self.species_num) if v}
        self.counts, = self.hist.series([key])
        self.widget.ax.clear()
        self.widget.ax.plot(self.time, self.counts)
        self.widget.ax.set(xlabel="Time (s)", ylabel="Count")
        if INDEPENDENT:
            self.widget.draw()
            self.png.setEnabled(True)
        else:
            self.widget.canvas.draw()
        self.pushButtonSaveComplex.setEnabled(True)


class Runner(QThread):
    def __init__(self, parent, exe, plan, root):
        super().__init__(parent)
        self.exe, self.plan, self.root = exe, plan, root
        self.stop = _native.Stop()
        self.record = None
        self.error = ""

    def run(self):
        try:
            row, = self.plan.run(self.exe, self.root, [1], 1, stop=self.stop)
            self.record = json.loads(row)
        except Exception as exc:
            self.error = str(exc)


class Window(ui.SimulationApp):
    def __init__(self, path=None, seed=None, coordinates=None):
        super().__init__()
        self.setWindowTitle("GROOVE Studio")
        self.label.setText("GROOVE Studio" if INDEPENDENT else "GROOVE")
        self.pushButtonSelectNERDSS.setText("Executable…")
        self.pushButtonVisualizeTraj.setText("Play saved trajectory")
        self.label_2.setText("Input or run")
        self.pushButtonInstallNERDSS.setText("Install a local GROOVE archive…")
        self.commandLinkButtonKillSimulation.setText("Stop")
        self.commandLinkButtonKillSimulation.setEnabled(False)
        self.lineEditNERDSSExe.setText(os.environ.get("GROOVE_DESKTOP_ENGINE", ""))
        self.lineEditInputsFolder.setText(str(path or ""))
        self.lineEditInputsFolder.setPlaceholderText("Select a folder or enter an .inp path")
        self.seed = QLineEdit(self.Simulation)
        self.seed.setPlaceholderText("Auto")
        self.seed.setText(str(seed) if seed is not None else "")
        self.seed.setToolTip("Blank chooses and records a new seed for each run")
        self.coords = QLineEdit(self.Simulation)
        self.coords.setText(str(coordinates or ""))
        self.coords.setPlaceholderText("Optional coordinates")
        choose = QPushButton("Coordinates…", self.Simulation)
        choose.clicked.connect(self.select_coordinates)
        self.plainTextEdit.setReadOnly(True)
        self.plainTextEdit.setPlainText("Choose an input. Each run gets a new folder and a recorded seed.")
        self.result_path = QLineEdit(self.tab)
        self.result_path.setPlaceholderText("Default to input or select a previous run")
        browse = QPushButton("Browse…", self.tab)
        browse.clicked.connect(self.select_output)
        if INDEPENDENT:
            self.attach_fields(choose, browse)
        else:
            self.seed.setGeometry(130, 136, 120, 30)
            QLabel("Seed", self.Simulation).setGeometry(20, 136, 101, 30)
            self.coords.setGeometry(260, 136, 231, 30)
            choose.setGeometry(500, 136, 131, 30)
            QLabel("Saved run", self.tab).setGeometry(24, 282, 100, 30)
            self.result_path.setGeometry(120, 282, 375, 30)
            browse.setGeometry(500, 282, 112, 30)
        self.progress_timer = QTimer(self)
        self.progress_timer.timeout.connect(self.update_progress)
        self.auto_seeds = set()
        self.last_result = None
        self.last_error = ""
        if path is not None:
            self.tabWidget.setCurrentWidget(self.Simulation)

    def select_coordinates(self):
        path, _ = QFileDialog.getOpenFileName(self, "Initial coordinates")
        if path:
            self.coords.setText(path)

    def select_nerdss(self):
        path, _ = QFileDialog.getOpenFileName(self, "GROOVE executable")
        if path:
            self.lineEditNERDSSExe.setText(path)

    def install_nerdss(self):
        archive, _ = QFileDialog.getOpenFileName(self, "Local GROOVE package", "", "GROOVE (*.tar.gz)")
        if not archive:
            return
        base = QFileDialog.getExistingDirectory(self, "Create a GROOVE directory under…")
        if base:
            try:
                sums = Path(archive).parent / "SHA256SUMS"
                exe = install_archive(archive, Path(base) / "GROOVE",
                                      checksums=sums if sums.is_file() else None)
                self.lineEditNERDSSExe.setText(str(exe))
            except (OSError, ValueError, subprocess.CalledProcessError) as exc:
                QMessageBox.warning(self, "Installation failed", str(exc))

    def select_output(self):
        path = QFileDialog.getExistingDirectory(self, "Choose a saved run")
        if path:
            self.result_path.setText(path)

    def project(self, output=False):
        saved = self.result_path.text().strip() if output else ""
        text = saved or self.lineEditInputsFolder.text().strip()
        if not text:
            raise ValueError("Select an input or run on the Simulation tab.")
        path = Path(text).expanduser().resolve(strict=True)
        if path.is_file():
            return path.parent, path
        if path.name == "DATA" and not (path / "DATA").exists():
            path = path.parent
        return path, None

    def run_simulation(self):
        if self.process is not None:
            return
        try:
            root, input_path = self.project()
            plan = _native.Launch()
            plan.input = input_path or _model(root)
            _native.check_model(plan.input)
            program = self.lineEditNERDSSExe.text().strip()
            exe = resolve_nerdss_executable(program or None)
            if self.coords.text().strip():
                plan.coordinates = Path(self.coords.text().strip()).expanduser().resolve(strict=True)
            value = self.seed.text().strip()
            if value:
                seed = int(value)
                if not 0 <= seed <= 0xffffffff:
                    raise ValueError("Seed must be an unsigned 32-bit integer")
            else:
                seed = secrets.randbelow(0xffffffff) + 1
                while seed in self.auto_seeds:
                    seed = secrets.randbelow(0xffffffff) + 1
                self.auto_seeds.add(seed)
            plan.seed = seed
            self.project_view = Simulation(root)
            directory = Path(mkdtemp(prefix="groove-run-", dir=root))
        except (OSError, ValueError, OverflowError) as exc:
            QMessageBox.warning(self, "Cannot start simulation", str(exc))
            return
        self.last_result = None
        self.last_error = ""
        self.process = Runner(self, exe, plan, directory)
        self.process.finished.connect(self.finished_run)
        self.commandLinkButtonRunSimulation.setEnabled(False)
        self.commandLinkButtonKillSimulation.setEnabled(True)
        self.progressBar.setValue(0)
        self.plainTextEdit.setPlainText(f"Running with seed {seed}\n{directory / '1'}")
        self.process.start()
        self.progress_timer.start(350)

    def kill_simulation(self):
        if self.process is not None:
            self.process.stop.request()
            self.commandLinkButtonKillSimulation.setEnabled(False)

    def update_progress(self):
        if self.process is not None:
            try:
                value = self.project_view.calculate_progress_percentage(self.process.root / "1")
                self.progressBar.setValue(value)
            except (OSError, ValueError, KeyError):
                # Keep the last progress until the next complete table row.
                pass

    def finished_run(self):
        self.progress_timer.stop()
        self.last_result = self.process.record
        self.last_error = self.process.error
        self.process.deleteLater()
        self.process = None
        self.commandLinkButtonRunSimulation.setEnabled(True)
        self.commandLinkButtonKillSimulation.setEnabled(False)
        if self.last_result:
            row = self.last_result
            if row["status"] == "completed":
                self.progressBar.setValue(100)
                self.result_path.setText(row["directory"])
            self.plainTextEdit.setPlainText(
                f"{row['status'].capitalize()}   •   Seed {row['seed']}\n{row['directory']}\n"
                f"{row.get('error') or 'Open Output to view the saved files.'}")
        else:
            self.plainTextEdit.setPlainText(self.last_error)

    def closeEvent(self, event):
        if self.process is not None:
            event.ignore()
            self.statusbar.showMessage("Finish or stop the current run before closing.", 5000)
        else:
            super().closeEvent(event)

    def view(self, dialog):
        try:
            root, model = self.project(output=True)
            if dialog is Player:
                view = Player(self, Trajectory(root, model=model))
            else:
                view = dialog(self, str(root / "DATA" if (root / "DATA").is_dir() else root))
            view.setAttribute(ui.Qt.WidgetAttribute.WA_DeleteOnClose)
            view.open()
        except (OSError, ValueError, IndexError, ImportError) as exc:
            QMessageBox.warning(self, "Cannot open output", str(exc))

    def visualize_traj(self):
        self.view(Player)

    def plot_copy_num(self):
        self.view(ui.PlotCopyNum)

    def plot_complex(self):
        self.view(ComplexView)


def show(path=None, seed=None, coordinates=None):
    app = QApplication([])
    window = Window(path, seed, coordinates)
    window.show()
    app.exec()
