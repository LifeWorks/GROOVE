# GROOVE Studio

[Open a saved study](experiment-review.md#open-the-study-in-studio) to view several counts without a new simulation.

[1.2.0 notes](../rust/releases/v1.2.0.md) · [Install the native desktop](studio-installation.md) · [First project](first-project.md) · [Illustrated tutorial](studio-tutorial.md) · [Platforms](platform-support.md) · [Troubleshooting](troubleshooting.md)

## Choose a window

The Linux **native desktop** takes an existing model through a local
simulation, restart, data analysis and figure export without Python, Qt,
ioNERDSS or MPI. It runs directly as `groove-studio`. Use `groove studio` to find the native program
beside `groove` or on PATH. If it is absent, the ordinary project launcher
tries Qt. Explicit `--native` requires the Rust installation. `groove gui`
retains the Qt default. Older commands with `--coordinates` or `--seed`
keep using the Python workbench.

| Workflow | Entry | What you need |
|---|---|---|
| [Inspect template sites](studio-model-projects.md#inspect-a-template) | `groove studio --geometry model.inp` | Installed native desktop and its templates |
| [Restore an editable model](studio-model-projects.md) | `groove studio model.groove.json` | Native desktop and a new destination |
| Native editing, runs, restarts and charts | `groove studio --native` or `groove-studio` | The native desktop folder, X11 and OpenGL |
| [Replay a 3D trajectory](studio-trajectory.md) | `groove studio --native --trajectory RUN` | Native desktop and saved PDB or XYZ with model files |
| Open old results in Rust | `groove studio --native project --out new-export` | A project or saved run. The export destination must be new. |
| Qt simulation and playback | `groove studio --qt` or `groove studio model.inp --seed 123` | [Desktop wheel profile](python-installation.md), graphical session and a serial solver for runs |
| Open a saved run in Qt | `groove gui completed-run` | Python desktop profile and a display |
| Original input generator | `groove gui --tk --out new-inputs` | Wheel, NumPy and a Python installation with Tk |
| No display | `groove inspect`, `groove analyze` and `groove plot` | [Serial package](getting-started.md) |

## Parameter studies

Open **Experiments** with **Alt+8** to read a model or load a CLI plan. The form supports single-field scans. Open a [named multi-edit design](experiments.md#supported-parameters) as JSON to run it without re-entering fields. Check the seeds on Preview, then use Tasks to stop, resume, inspect and retry. Comparison reads saved data. The [illustrated guide](experiments-tutorial.md) shows the controls and a real example.

## Explore with Rust

Open [a project](studio-projects.md), an individual `.inp` or `.mol`
file, or a folder containing saved runs. Follow the tabs in the top row.

| Area | First action |
|---|---|
| Project | [Choose the workspace](studio-projects.md), browse models and runs, and optionally save project-relative settings. |
| Model | [Edit a parameter](studio-model-editor.md), [inspect a template](studio-model-projects.md), check changes and save an editable snapshot. |
| Simulation | [Review the plan and start](studio-simulation.md), monitor logs, stop, [continue or replay](studio-restart.md). |
| Results | [Find a table](studio-results.md), inspect a run record, join native segments or [compare replicas](studio-analysis.md). |
| Analysis | [Inspect curves](studio-plotting.md), uncertainty bands and size distributions. |
| Export | [Write numerical data and figures](studio-export.md) in CSV, SVG or PNG. |
| 3D | [Seek saved frames](studio-trajectory.md), inspect complexes and export coordinates, an image and view settings. |
| Experiments | [Freeze and run a parameter scan](experiments-tutorial.md), recover replicas and review contrasts. |

![Recorded complex in GROOVE Studio](../rust/reports/studio08/guide/inspector.png)

Press F1 for [keyboard shortcuts](studio-keyboard-shortcuts.md). The
native window and solver are separate processes. Use the local desktop
on a workstation. For remote jobs, [submit with PBS](kodiak.md) and
copy back the run tree to open in Studio.

## Run and review

These steps use the **optional Qt** window. In Bash, select a Python
environment with `export GROOVE_PYTHON="$PWD/desktop/bin/python"`.
In Fish use `set -gx GROOVE_PYTHON "$PWD/desktop/bin/python"`. These
choices affect the current shell. Use `groove doctor` for an inventory.

1. Open an existing input or select a project with a single input. Select
   **Check input**. Use **View or edit a copy** to save a new file beside
   the referenced molecule files. The copy is checked when saved.
2. Confirm the executable and optional initial coordinates. Set a seed to
   replay a trajectory or leave it blank to record a fresh one. Press
   **Start simulation**. Check the log panel and progress bar. Use **Stop**
   before closing an active run. Each attempt has a separate directory.
3. Choose **Output**. Use the latest completed run or browse to another
   saved run. Select copy number columns, choose separate traces or a sum
   and click **Plot**. Export the displayed data as CSV or the chart as PNG.
   For complex counts, set the composition before plotting.
4. Select **Play saved trajectory** for saved PDB frames. Pause, resume
   and close the viewer. Check physical times when frames are sparse.

The original compatible installation loads the legacy Qt controls,
including its specialized interface. Use a separate desktop profile
without ioNERDSS for the [GROOVE layouts](../rust/reports/studio06/desktop/).
The simulation runner is shared. For larger studies use
[batch or PBS](reproducibility.md).
