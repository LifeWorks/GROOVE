"""Time released Qt actions in its isolated desktop installation under Xvfb."""
from __future__ import annotations

from pathlib import Path
from time import perf_counter_ns as now
from unittest.mock import patch
import json
import os

from PyQt6.QtCore import QTimer
from PyQt6.QtTest import QTest
from PyQt6.QtWidgets import QApplication, QFileDialog, QMessageBox, QPlainTextEdit, QPushButton

import groove
from groove import _qt as qt


def main():
    assert qt.INDEPENDENT and groove.__version__ == "0.6.0"
    root = Path.cwd()
    summaries = {}
    warnings = []
    app = QApplication([])
    w = qt.Window(seed=123)
    assert w.lineEditNERDSSExe.text() == os.environ["GROOVE_DESKTOP_ENGINE"]
    w.show()
    QTest.qWait(180)

    def timed(name, action, until=None):
        start = now()
        action()
        app.processEvents()
        if until is not None:
            while not until():
                assert now() - start < 20_000_000_000 and not warnings, (name, warnings)
                QTest.qWait(1)
        summaries[name] = now() - start
        assert not warnings, warnings
        print(name, summaries[name], flush=True)
        (root / "timings.json").write_text(json.dumps(summaries, indent=2))

    def warning(parent, title, message, *more):
        warnings.append([title, message])

    with patch.object(QMessageBox, "warning", warning):
        model, edited = root / "example/model.inp", root / "example/model-edited.inp"
        with patch.object(QFileDialog, "getOpenFileName", return_value=(str(model), "")):
            w.open_input.click()
        assert w.lineEditInputsFolder.text() == str(model)
        original = model.read_bytes()

        def edit():
            dialog = QApplication.activeModalWidget()
            field = dialog.findChild(QPlainTextEdit)
            summaries["open_model"] = now() - begin
            text = field.toPlainText()
            assert "nItr = 5" in text
            timed("edit", lambda: field.setPlainText(text.replace("nItr = 5", "nItr = 7")))
            save = next(b for b in dialog.findChildren(QPushButton) if "Save copy" in b.text())
            with patch.object(QFileDialog, "getSaveFileName", return_value=(str(edited), "")):
                save.click()

        QTimer.singleShot(0, edit)
        begin = now()
        w.preview.click()
        assert model.read_bytes() == original
        assert edited.read_bytes() == original.replace(b"nItr = 5", b"nItr = 7")
        w.statusbar.clearMessage()
        timed("check", w.validate.click)
        assert "Last iteration 6" in w.statusbar.currentMessage()
        w.lineEditInputsFolder.setText(str(root / "long/uni_reverse.inp"))
        timed("running", w.commandLinkButtonRunSimulation.click,
              lambda: (w.process.root / "1/run.json").exists()
              and '"running"' in (w.process.root / "1/run.json").read_text())
        out = w.process.root / "1/DATA/copy_numbers_time.dat"
        timed("active_switch", lambda: w.tabWidget.setCurrentWidget(w.tab))
        assert w.tabWidget.currentWidget() is w.tab and w.process is not None
        w.tabWidget.setCurrentWidget(w.Simulation)
        timed("progress_after_receipt", lambda: None,
              lambda: out.exists() and "\n0.01," in out.read_text())
        w.grab().save("running.png")
        timed("cancel", w.commandLinkButtonKillSimulation.click, lambda: w.process is None)
        assert w.last_result["status"] == "cancelled" and w.last_result["seed"] == 123
        w.result_path.setText(str(root / "series/box_bind_protein"))
        w.tabWidget.setCurrentWidget(w.tab)
        app.processEvents()
        timed("series", w.pushButtonPlotCopyNum.click)
        dialog = w.findChild(qt.ui.PlotCopyNum)
        assert dialog is not None and dialog.isVisible()
        assert len(dialog.time) == 1001 and dialog.drawn[0] == ["IL(m)"]
        dialog.radioButtonPlotSep.setChecked(True)

        def select(multi=False):
            if multi:
                dialog.listWidgetSpecies.item(2).setSelected(True)
            else:
                dialog.listWidgetSpecies.setCurrentRow(1)
            dialog.pushButtonPlotSpecies.click()

        timed("switch", select)
        assert dialog.drawn[0] == ["A(a)"]
        with patch.object(QFileDialog, "getSaveFileName", return_value=("counts.csv", "")):
            timed("csv", dialog.pushButtonSaveSpecies.click)
        with patch.object(QFileDialog, "getSaveFileName", return_value=("counts.png", "")):
            timed("png", dialog.png.click)
        timed("add_curve", lambda: select(True))
        assert dialog.drawn[0] == ["A(a)", "A(a!1).IL(m!1)"]
        dialog.grab().save("multicurve.png")
        dialog.close()
        w.close()
        app.processEvents()
        assert not warnings and not w.isVisible()


if __name__ == "__main__":
    main()
