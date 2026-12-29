# Native desktop interaction checks

Use the [qualification criteria](NATIVE_STUDIO_DEFINITION_OF_DONE.md)
with the [scenario register](NATIVE_STUDIO_WORKFLOW_REPORT.md).
[The driver](studio/examples/x11_drive.rs) connects to the X server,
discovers the mapped GROOVE Studio window, sends XTest pointer and
keyboard events, waits for window titles and observable files, and
captures the actual window. All operations below are run in PBS.
This driver does not link to Studio's view model or set application state.

| Source | Observable assertions |
|---|---|
| [Editor](pbs/native_editor.events) | Check zero, undo, edit, undo and redo, validate and save a copy. Compare the original before and after. Change theme and resize. |
| [Dialog](pbs/native_dialog.events) | Project creation and reopening through metadata, location errors, a missing template, unsaved draft decision and prevention of an unintended launch behind a modal dialog. |
| [Run](pbs/native_run.events) | Coordinates and seed preview, a repeated Start action, recorded output, continuation, join, replica choices, automatic seeds, replay, failure, active close prompt, cancellation and a new success. |
| [Analysis](pbs/native_analysis.events) | Navigate the run journal, compare two runs and exercise tables, plots, interval selection, errors and ten exports. Open the exported CSV in Studio again. |
| [Explore](pbs/native_explore.events) | Cancel an active scan, rediscover a historical tree, change run by pointer, refresh, zoom, pan, reset and read the original grid back. |
| [Installed](pbs/native_example.events) | Click the welcome page's example button inside the extracted program and check the shipped deck. |
| [Upgrade](pbs/native_upgrade.events) | Inspect a 0.6.0 batch, restore a checkpoint, continue and join. |
| [Viewer compatibility](studio/examples/x11_smoke.rs) | Preserve the original 0.6.0 path, reload, field selection and fixed destination. |

[Workstation jobs](pbs/native_workbench.pbs) export the requested revision
before building. [Execution](pbs/native_interactions.sh) controls the
environment of the program under test. [Run](pbs/native_validate.py),
[plot](pbs/native_plots.py) and [large file](pbs/native_explore.py)
checks independently inspect bytes, projections and state. Absolute
coordinates are specific to 1250 × 810 with the bundled fonts and
standard Xvfb scaling. The pointer checks use real application controls.
Other tests deliberately exercise keyboard paths, including short-chord
timing. All earlier failed jobs remain [indexed](reports/studio07/jobs.tsv).
