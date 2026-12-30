# Charts and trajectories

[GROOVE Studio](README.md#groove-studio) · [Installation](getting-started.md)

Choose a chart for counts or statistics, a movie for a saved trajectory
and Simularium for exchanging individual coordinates. Rendering saved
frames does not advance the simulation.

## A chart with only the serial executable

In a run with the [replay input](../rust/tests/fixtures/sites/replay/),
the following commands extract one copy-number series and write an SVG.

```bash
groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat > counts.csv
groove plot counts.csv --y 'A(c)' --title 'Sites & time' --y-label 'Count' --ylim 0 4 --out counts.svg
```

See the [CLI walkthrough](cli-reference.md) for the preceding run and
[the notebook](examples/analysis.ipynb) for plotting a table in Python.

## Explore a run interactively

Open **Results → 3D** in the [native desktop](studio-trajectory.md). A saved
PDB or XYZ trajectory can be reviewed without the Python movie stack.
Choose the real continuation folder to follow a restart. Draw a PNG and
save the corresponding coordinate rows and camera settings with **Alt+E**.

## Movies on a compute node

Use the optional wheel in an activated environment. The CLI starts
`python3` or the interpreter selected by `GROOVE_PYTHON`. Install
the movie and Simularium dependencies for this section. Each works
in a separate [profile](python-installation.md#choose-a-profile) without
ioNERDSS. Use `full` for the original renderer and both operations in
one environment. The independent renderer uses different colors and
layouts. Check the [source times and coordinates](../rust/reports/studio06/media/)
when comparing exports. Start in a new
copy of the replay input. These lines work in Bash or Fish.

```bash
groove batch start model.inp -c coords.txt --out replicas --seed 123
groove movie replicas/1 --out movie.gif --size 360 240 --fps 5 --source pdb --frames-dir pdb --legend
groove movie replicas/1 --out movie.mp4 --size 360 240 --fps 5 --source xyz --frames-dir xyz --stride 2 --view 10 25
groove convert simularium replicas/1 --out text.simularium --json
```

The [first movie](../rust/reports/io05/visuals/movie.gif) uses all five
snapshots. The [second](../rust/reports/io05/visuals/movie.mp4) uses
iterations 0, 2 and 4. Playback rate and frame selection do not change
the simulation time recorded in a frame.

![Final XYZ frame at 1.2 microseconds](../rust/reports/io05/visuals/xyz-last.png)

The movie reader looks for PDB frames first, then XYZ. Keep the
`.mol` files beside the input for XYZ. Use `--model FILE` when the input
is ambiguous. Keep paths for the new movie and frames unused.
MP4 requires FFmpeg with libx264. If the system copy lacks that codec,
the adapter can use imageio-ffmpeg in a child process. GIF and PNG work
without a video encoder.

## In Python

```python
from groove import Trajectory
trajectory = Trajectory("replicas/1")
print(trajectory.timestamps())
trajectory.simularium("binary.simularium")
```

Use pandas 2 for Simularium, including in the ioNERDSS 2.2.5 compatibility environment. Preserve all numeric
PDB files, the original box and the time step. The [readback test](../rust/reports/io05/visuals/)
checks identity, times, spatial units and centered coordinates.

PyMOL and OVITO require [separate compatible environments](../rust/reports/io05/viewers/).
Call `trajectory.pymol("pymol", viewport=(400, 300), timestamp_font_size=12)`
in an isolated PyMOL process for images and `times.csv`. Set
`add_timestamp_overlay=False` to keep the label off the image. A time
table is still produced. `trajectory.ovito("ovito.gif", fps=5)` uses the
deprecated XYZ viewer with OVITO. On Kodiak the viewer checks required
a virtual X display with GLX. For routine headless work use `groove movie`.

## Interactive work

The [native template view](studio-model-projects.md#inspect-a-template)
shows local coordinates and state labels. [Results → 3D](studio-trajectory.md)
shows recorded positions. Use `groove studio` for the installed Rust desktop.

The [native workbench](studio-plotting.md) draws curves and bands and
[exports CSV, SVG and PNG](studio-export.md). See the [Studio guide](studio.md)
for the optional Python desktop profile. The steps below describe the original
compatible window in `full`.

For desktop use, configure an interactive display and activate the wheel
environment. Tk uses the same [input editor](../gui.py) as the repository.
Qt adds a launch tab, two count views and playback. On a cluster, open a
session with a compute allocation and a working display. Use a new writable
project folder with a copy of the replay input.

```bash
groove gui --tk --out "tk files"
groove gui model.inp --coordinates coords.txt --seed 123
```

* In Tk, select **Molecules**, enter `A`, two copies, site `s: 1 0 0` and
  bond `com s`. Choose **Add Molecule**, then **Generate .inp File**.
  After closing, run `groove check "tk files/parms.inp"`. Choose a new
  directory each time. The editor writes files as you work.
* In **Simulation**, choose **Run Simulation**. The selected executable
  defaults to the invoking GROOVE. **Install a local GROOVE archive** uses
  `groove-study` on PATH, a new prefix and the adjacent checksum file if
  present. It does not fetch or compile an engine. To repeat an explicit
  stream keep the seed. For independent runs leave it blank. Read the actual
  seed, command, status and destination in the new run's `run.json`.
  **Stop** terminates this local solver and records a cancellation. It
  does not manage scheduled PBS jobs.
* In **Output**, select the saved run or keep the last completed one.
  Choose **Plot Copy Number**, select `A(c)`, then **Plot** and **Save CSV**.
  For **Plot Complex**, enter the exact composition and plot its counts
  across all saved times, including zero in empty frames.
* Use **Play saved trajectory** to see the original iterations and times.
  **Pause** holds the current frame. Press **Play** to continue and
  **Quit** to return. It reads the numeric names of GROOVE PDB snapshots.
  Blue points are centers, gold points are sites. Missing saves produce
  gaps in physical time. Movie speed is a display choice.

A desktop session is separate from notebook kernels and the optional OVITO
and PyMOL environments. Missing display, Qt platform libraries or OpenGL
support can prevent a viewer from opening. See the [desktop checks](../rust/reports/io05/desktop/).
