# Charts and trajectories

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

## Movies on a compute node

Use the optional wheel in an activated environment. The CLI starts
`python3` or the interpreter selected by `GROOVE_PYTHON`. Install
the movie and Simularium dependencies for this section. Start in a new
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

Use pandas 2 with ioNERDSS 2.2.5 for Simularium. Preserve all numeric
PDB files, the original box and the time step. The [readback test](../rust/reports/io05/visuals/)
checks identity, times, spatial units and centered coordinates.

PyMOL and OVITO require [separate compatible environments](../rust/reports/io05/viewers/).
Call `trajectory.pymol("pymol", viewport=(400, 300), timestamp_font_size=12)`
in an isolated PyMOL process for images and `times.csv`. Set
`add_timestamp_overlay=False` to keep the label off the image. A time
table is still produced. `trajectory.ovito("ovito.gif", fps=5)` uses the
deprecated XYZ viewer with OVITO. On Kodiak the viewer checks required
a virtual X display with GLX. For routine headless work use `groove movie`.
