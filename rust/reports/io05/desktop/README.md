# Interactive editor, simulation and analysis

[Receipts](receipts.tsv) · [Exercise](../../../python/tests/pygui.py) ·
[Desktop adapter](../../../python/python/groove/_qt.py) ·
[User instructions](../../../../docs/visualization.md#interactive-work)

The checks run the installed wheel and both event loops under a virtual
X display with GLX. The compute node lacked libxcb-cursor.so.0 in
[378389](../visuals/378389.log.txt). [378390](378390.log.txt)
used a [private environment](x11.explicit.txt) with the extra library
[visible only to the test](private-x11.body.sh). The Qt window and the Tk
application both opened. There was no change to the login environment.

| Check | Original or independent observation | Installed result |
|---|---|---|
| Tk defaults | [378392](378392.log.txt) ran the [original](reference.body.sh). Its [default Dr field](upstream.mol.txt) has four components. | The wheel includes the repository [editor](../../../../gui.py), previously corrected in [#115](https://github.com/LifeWorks/GROOVE/issues/115). [Three components](packaged.mol.txt), two copies and last iteration 999 were checked through both interfaces. |
| Simulation | CLI replay of [the same inputs](../../../tests/fixtures/sites/replay/), coordinates and explicit seed 123. | Identical copy table, last PDB and native restart. Two subsequent runs with the blank seed field produced distinct saved streams in separate directories. |
| Stop | [378397](378397.log.txt) at 7aae037e held one local process with one replica queued. | [The runner test](../../../python/tests/pystop.py) stopped the live child, kept the next one from launching and read back both cancelled records. [378398](378398.log.txt) passed all 15 command and workflow checks. |
| Data | [Copy numbers](species.csv) from the same replay. Dimer counts from the saved histogram. | Selected A(c) is 3, 2, 3, 2, 3 at 0.3 µs intervals. The plotted dimer counts are 0, 1, 0, 1, 0. A file picker was replaced only to select the CSV destination. |
| [#669](https://github.com/LifeWorks/GROOVE/issues/669) | 378392 showed 0.10000 s at the second saved frame. The input uses lower-case timestep and the measured second time is 3e-7 s. | Numeric filenames 1, 3 and 10 give 0.3, 0.9 and 3 µs even without a zero snapshot. Play, pause, resume and quit work. The test checks all nine positions against the original PDB at GL display precision. |
| [#672](https://github.com/LifeWorks/GROOVE/issues/672) | On the [varying histogram](late.txt) from the reader tests, the original selector offered only A and B. | The new widget draws on the native reader. Selecting three AA through the dialog returns [0, 0, 2](complex.csv), including the empty step and excluding A. |

[378400](378400.log.txt) tested cab09793. [378403](378403.log.txt)
at 4cdeb6fd added the late-species control and repeated the interactive
checks. Both closed their event loops normally. PyQt6, pyqtgraph,
PyOpenGL, Tk, NumPy and the optional reference package remain runtime
dependencies for their respective interfaces. The model and plot widgets
are optional. The integration does not install the upstream solver.

![Qt run form](window.png)
![Selected series](copy.png)
![Playback window](playback.png)

The two PBS stages are `pystop` and `pygui` in
[io05.pbs](../../../pbs/io05.pbs). Use `X11_LIB` for the private library
directory if needed. The original job directories, including intermediate
program output, are preserved in `target/pbs/<job>.bcm11`.
