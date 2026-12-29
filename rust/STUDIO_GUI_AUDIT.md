# Desktop scope and implementation audit

[Decision](STUDIO_GUI_DECISION.md) · [Migration plan](STUDIO_GUI_MIGRATION_PLAN.md) · [User guide](../docs/studio.md)

## What already worked

The standalone [Tk editor](../gui.py) writes inputs using Tk and NumPy.
The packaged copy is exposed as `groove._tk`. The separate
[Qt entry point](python/python/groove/desktop.py) formerly loaded the
entire 2.2.5 provider before [the adapter](python/python/groove/_qt.py)
could construct a window. The provider's `nerdss_guis/nerdss.py` supplied
the application shell, player layout, copy chart and complex controls.
The adapter already owned launch, cancellation, progress and corrections
to frame labels and late-appearing species. The [0.5.0 checks](reports/io05/desktop/)
therefore verified an integrated desktop, with a mandatory dependency for Qt.

## What each path does now

| User action | Implementation | Limits and evidence |
|---|---|---|
| Open a model or result | [New window](python/python/groove/_widgets.py) with two tabs or original window via compatibility | Enter a path, select a folder or open a file. The native viewer also discovers nested saved runs. |
| Review and edit | SimulationApp.edit_copy and _native.check_model, or Tk editor | Explicit separate file, original preserved. Tk creates new inputs. |
| Configure, run, monitor and stop | Window.run_simulation, Runner, _native.Launch and Stop | One local run at a time. Log panel, percentage, working directory and saved status. Use batch or study for campaigns. |
| Repeats and provenance | Separate recorded seeds and run directories | Two automatic repeats and a fixed stream matched [the checks](reports/studio06/desktop/). No automatic scheduler submission. |
| Time series and figures | _native.counts, _native.Histogram, Matplotlib, CSV and PNG controls | Separate traces and sum, exact sample times and late compositions. The compatibility installation keeps the original chart classes. |
| Playback | Player, _native.pdb_atoms, Trajectory.timestamps, pyqtgraph and OpenGL | Three-dimensional saved PDB, physical times, pause and resume. Missing display or system libraries require a different host. |
| Native project explorer | [Rust snapshot reader](studio/src/results.rs) and [egui window](studio/src/main.rs) | Loads a table in a worker, selects one column, charts points and exports CSV and SVG. No Python, job launch or 3D playback. |
| Headless and large studies | CLI and optional notebook, study driver on PBS | Tables can be streamed by the CLI. Interactive views hold a selected table. No claim of unlimited GUI scalability. |

The [independent Qt pilot](reports/studio06/desktop/) used 16 wheels
(168,445,873 bytes), down from 55 (274,335,828 bytes). The
[compiled explorer](reports/studio06/native/) was 12,470,160 bytes.
Those quantities describe different components. See the matched deployment
measurements for installed sizes and startup. Display server, graphics
driver and toolkit libraries belong to the host.
