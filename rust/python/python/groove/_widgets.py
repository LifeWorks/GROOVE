"""GROOVE Studio's optional Qt layouts. Use the shared runner, frame reader and tables."""
from __future__ import annotations

import csv
from pathlib import Path

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import (
    QAbstractItemView, QDialog, QFileDialog, QFormLayout, QHBoxLayout, QLabel, QLineEdit,
    QListWidget, QMainWindow, QMessageBox, QPlainTextEdit, QProgressBar, QPushButton,
    QRadioButton, QTabWidget, QVBoxLayout, QWidget,
)
from matplotlib.backends.backend_qtagg import FigureCanvasQTAgg
from matplotlib.figure import Figure

from . import _native
from .trajectory import _model


def row(*widgets):
    layout = QHBoxLayout()
    for widget in widgets:
        layout.addWidget(widget, int(isinstance(widget, QLineEdit)))
    return layout


def button(text, action):
    widget = QPushButton(text)
    widget.clicked.connect(action)
    return widget


class SimulationApp(QMainWindow):
    """The action methods live in _qt.Window for both window implementations."""

    def __init__(self):
        super().__init__()
        self.process = None
        self.resize(830, 560)
        self.statusbar = self.statusBar()
        shell = QWidget()
        self.setCentralWidget(shell)
        panel = QVBoxLayout(shell)
        panel.setContentsMargins(18, 15, 18, 10)
        panel.setSpacing(13)
        self.label = QLabel()
        self.label.setStyleSheet("color:#00716d; font-size:22px; font-weight:600")
        panel.addWidget(self.label)
        self.tabWidget = QTabWidget()
        panel.addWidget(self.tabWidget)
        self.Simulation, self.tab = QWidget(), QWidget()
        self.tabWidget.addTab(self.Simulation, "Simulation")
        self.tabWidget.addTab(self.tab, "Output")
        content = QVBoxLayout(self.Simulation)
        content.setSpacing(12)
        form = self.form = QFormLayout()
        content.addLayout(form)
        self.lineEditInputsFolder = QLineEdit()
        self.label_2 = QLabel()
        self.open_input = button("Open file…", self.choose_file)
        self.open_folder = button("Folder…", self.choose_folder)
        form.addRow(self.label_2, row(self.lineEditInputsFolder, self.open_input, self.open_folder))
        self.lineEditNERDSSExe = QLineEdit()
        self.pushButtonSelectNERDSS = button("Choose", self.select_nerdss)
        self.pushButtonInstallNERDSS = button("Install", self.install_nerdss)
        form.addRow("Engine", row(self.lineEditNERDSSExe, self.pushButtonSelectNERDSS,
                                  self.pushButtonInstallNERDSS))
        self.preview = button("View or edit a copy…", self.edit_copy)
        self.validate = button("Check input", self.check_input)
        self.commandLinkButtonRunSimulation = button("Start simulation", self.run_simulation)
        self.commandLinkButtonRunSimulation.setStyleSheet(
            "QPushButton:enabled {background:#00716d;color:white;padding:7px 12px;border-radius:4px}")
        self.commandLinkButtonKillSimulation = button("Stop", self.kill_simulation)
        content.addLayout(row(self.preview, self.validate, self.commandLinkButtonRunSimulation,
                              self.commandLinkButtonKillSimulation))
        self.progressBar = QProgressBar()
        self.progressBar.setValue(0)
        content.addWidget(self.progressBar)
        content.addWidget(QLabel("Run log"))
        self.plainTextEdit = QPlainTextEdit()
        content.addWidget(self.plainTextEdit, 1)
        results = self.results = QVBoxLayout(self.tab)
        results.setSpacing(14)
        results.addWidget(QLabel("Open a saved run or use the result of the last completed simulation."))
        self.pushButtonPlotCopyNum = button("Plot copy numbers", self.plot_copy_num)
        self.pushButtonPlotComplex = button("Plot complex counts", self.plot_complex)
        self.pushButtonVisualizeTraj = button("Play", self.visualize_traj)

    def attach_fields(self, choose, browse):
        self.form.addRow("Seed", row(self.seed, QLabel("Initial coordinates"), self.coords, choose))
        self.results.addLayout(row(QLabel("Saved run"), self.result_path, browse))
        self.results.addLayout(row(self.pushButtonPlotCopyNum, self.pushButtonPlotComplex,
                                   self.pushButtonVisualizeTraj))
        self.results.addWidget(QLabel("Select a chart to export the underlying values or a PNG figure."))
        self.results.addStretch(1)

    def choose_file(self):
        path, _ = QFileDialog.getOpenFileName(self, "Open input", "", "GROOVE inputs (*.inp)")
        if path:
            self.lineEditInputsFolder.setText(path)

    def choose_folder(self):
        path = QFileDialog.getExistingDirectory(self, "Select a project folder")
        if path:
            self.lineEditInputsFolder.setText(path)

    def input_file(self):
        root, path = self.project()
        return path or _model(root)

    def check_input(self):
        try:
            path = self.input_file()
            last = _native.check_model(path)
            self.statusbar.showMessage(f"Valid input   •   Last iteration {last}   •   {path}")
        except (OSError, ValueError) as error:
            QMessageBox.warning(self, "Cannot read input", str(error))

    def edit_copy(self):
        try:
            path = self.input_file()
            text = path.read_text(encoding="utf-8")
        except (OSError, ValueError) as error:
            QMessageBox.warning(self, "Cannot open input", str(error))
            return
        dialog = QDialog(self)
        dialog.setWindowTitle(f"GROOVE Studio   •   {path.name}")
        dialog.resize(680, 525)
        panel = QVBoxLayout(dialog)
        panel.addWidget(QLabel("Save a separate .inp file beside its molecule files. The original stays unchanged."))
        editor = QPlainTextEdit(text)
        panel.addWidget(editor)

        def save():
            target, _ = QFileDialog.getSaveFileName(
                dialog, "Save new input", str(path.with_name(path.stem + "-copy.inp")), "Input (*.inp)")
            if not target:
                return
            try:
                with Path(target).open("x", encoding="utf-8") as handle:
                    handle.write(editor.toPlainText())
            except OSError as error:
                QMessageBox.warning(dialog, "Choose a new input file", str(error))
                return
            self.lineEditInputsFolder.setText(target)
            dialog.accept()
            self.check_input()

        panel.addLayout(row(button("Cancel", dialog.reject), button("Save copy and check", save)))
        dialog.exec()


class Ui_Form:
    def setupUi(self, dialog):
        dialog.setWindowTitle("GROOVE Studio   •   Saved trajectory")
        dialog.resize(770, 560)
        box = QVBoxLayout(dialog)
        self.labelMovie = QLabel()
        self.openGLWidgetMovie = QWidget()
        self.pushButtonPlay = QPushButton("Play")
        self.pushButtonPause = QPushButton("Pause")
        self.pushButtonQuit = QPushButton("Close")
        box.addWidget(self.labelMovie)
        box.addWidget(self.openGLWidgetMovie, 1)
        box.addLayout(row(self.pushButtonPlay, self.pushButtonPause, self.pushButtonQuit))


class Chart(QDialog):
    def layout_chart(self, name):
        self.setWindowTitle("GROOVE Studio   •   " + name)
        self.resize(850, 500)
        panel = QHBoxLayout(self)
        self.controls = QVBoxLayout()
        panel.addLayout(self.controls, 1)
        self.widget = FigureCanvasQTAgg(Figure(figsize=(5, 4), layout="constrained"))
        self.widget.ax = self.widget.figure.subplots()
        panel.addWidget(self.widget, 3)
        self.png = button("Save PNG…", self.save_png)
        self.png.setEnabled(False)

    def save_png(self):
        file, _ = QFileDialog.getSaveFileName(self, "Save new chart", "", "Image (*.png)")
        if file:
            try:
                with Path(file).open("xb") as stream:
                    self.widget.figure.savefig(stream, format="png", dpi=150)
            except (OSError, ValueError) as error:
                QMessageBox.warning(self, "Cannot save image", str(error))

    def save_table(self, names, values):
        file, _ = QFileDialog.getSaveFileName(self, "Save new table", "", "Table (*.csv)")
        if file:
            try:
                with Path(file).open("x", newline="", encoding="utf-8") as stream:
                    writer = csv.writer(stream)
                    writer.writerow(["Time (s)", *names])
                    writer.writerows(zip(self.time, *values, strict=True))
            except (OSError, ValueError) as error:
                QMessageBox.warning(self, "Cannot save table", str(error))


class PlotCopyNum(Chart):
    def __init__(self, parent, path):
        super().__init__(parent)
        self.fields, self.time, self.columns = _native.counts(str(Path(path) / "copy_numbers_time.dat"))
        if not self.fields or not self.time:
            raise ValueError("No copy number samples in this run.")
        self.layout_chart("Copy numbers")
        self.listWidgetSpecies = QListWidget()
        self.listWidgetSpecies.setSelectionMode(QAbstractItemView.SelectionMode.ExtendedSelection)
        self.listWidgetSpecies.addItems(self.fields)
        self.radioButtonPlotSep = QRadioButton("Separate traces")
        self.radioButtonPlotSum = QRadioButton("Sum selection")
        self.radioButtonPlotSep.setChecked(True)
        self.pushButtonPlotSpecies = button("Plot", self.draw_series)
        self.pushButtonSaveSpecies = button("Save CSV…", self.save_series)
        for widget in (QLabel("Select one or more columns"), self.listWidgetSpecies,
                       self.radioButtonPlotSep, self.radioButtonPlotSum,
                       self.pushButtonPlotSpecies, self.pushButtonSaveSpecies, self.png):
            self.controls.addWidget(widget)
        self.listWidgetSpecies.itemSelectionChanged.connect(self.reset_exports)
        self.radioButtonPlotSep.toggled.connect(self.reset_exports)
        self.listWidgetSpecies.setCurrentRow(0)
        self.draw_series()

    def reset_exports(self):
        self.pushButtonSaveSpecies.setEnabled(False)
        self.png.setEnabled(False)

    def draw_series(self):
        selected = sorted(index.row() for index in self.listWidgetSpecies.selectedIndexes())
        if not selected:
            return
        names = [self.fields[i] for i in selected]
        values = [self.columns[i] for i in selected]
        if self.radioButtonPlotSum.isChecked():
            names, values = ["Sum"], [[sum(sample) for sample in zip(*values, strict=True)]]
        self.widget.ax.clear()
        for name, series in zip(names, values, strict=True):
            self.widget.ax.plot(self.time, series, label=name)
        self.widget.ax.set(xlabel="Time (s)", ylabel="Copies")
        self.widget.ax.legend()
        self.widget.draw()
        self.drawn = names, values
        self.pushButtonSaveSpecies.setEnabled(True)
        self.png.setEnabled(True)

    def save_series(self):
        self.save_table(*self.drawn)


class PlotComplex(Chart):
    def setupUi(self, dialog):
        self.layout_chart("Complex counts")
        self.listWidgetComplex = QListWidget()
        self.pushButtonPlotComplexStoi = QPushButton("Set composition…")
        self.pushButtonPlotComplex = QPushButton("Plot")
        self.pushButtonSaveComplex = QPushButton("Save CSV…")
        for widget in (QLabel("Composition"), self.listWidgetComplex, self.pushButtonPlotComplexStoi,
                       self.pushButtonPlotComplex, self.pushButtonSaveComplex, self.png):
            self.controls.addWidget(widget)

    def save_complex(self):
        self.save_table(["Count"], [self.counts])
