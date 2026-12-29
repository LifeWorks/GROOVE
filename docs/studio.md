# GROOVE Studio

[Installation](python-installation.md) · [Platform limits](platform-support.md) · [Analysis](analysis.md) · [Display issues](troubleshooting.md)

Use the Qt window for a local run, analysis and playback. Use the separate
Rust explorer to browse saved copy numbers without Python. The Tk input
editor remains available. The serial simulator requires none of these tools.

## Choose a window

| Action | Command | Requirements |
|---|---|---|
| View or edit a copy, start and inspect a run | `groove studio model.inp --seed 123` | Desktop wheel profile, display and installed serial executable |
| Inspect an existing run | `groove gui completed-run` | Same desktop, no simulation is started |
| Prepare new inputs with Tk | `groove gui --tk --out new-inputs` | Wheel with NumPy and a Python installation with Tk |
| Browse results with Rust | `groove studio --native project --out new-export` | Optional `groove-studio` binary, X11 and OpenGL on Linux |

In Bash, select a virtual environment with `export GROOVE_PYTHON="$PWD/desktop/bin/python"`.
In Fish use `set -gx GROOVE_PYTHON "$PWD/desktop/bin/python"`. These
assignments affect the current shell. Run `groove doctor` to inspect it.
The native option finds `groove-studio` beside `groove` or on `PATH`.
The preview also runs directly without a solver installation.

## Run and review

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

## Explore with Rust

Open the path to a run containing `DATA/copy_numbers_time.dat`, its
`DATA` folder or a project containing saved runs up to three levels deep.
Press **Open project** or F5 to refresh. Select a run by its relative
path, then choose a column or press F6. Drag to pan and double-click to
reset the view. The chart labels short time axes in microseconds. Enter
a new folder under an existing parent, then press **Save CSV + SVG** or
F7. Both files use the loaded values and time in seconds, including
samples outside the zoomed area. Escape closes the window.

[Example screenshot](../rust/reports/studio06/native/view.png) ·
[CSV](../rust/reports/studio06/native/counts.csv) ·
[SVG](../rust/reports/studio06/native/counts.svg)

The preview handles copy numbers only. Use Qt for runs and 3D playback.
For a headless job, use `groove inspect`, `groove analyze` and `groove plot`.
