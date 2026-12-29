# Movies and interchange

[Receipts](receipts.tsv) · [Replay fixture](../../../tests/fixtures/sites/replay/) ·
[Trajectory adapter](../../../python/python/groove/trajectory.py) · [Usage](../../../../docs/visualization.md)

All examples use the same five saved iterations in a 60 nm box.
The frame times come from the iteration numbers and the model step of
0.3 µs. These checks exercise optional software. The Rust solver and
the native SVG renderer do not load it.

## Playback and time

* [378384](378384.log.txt) documented an unsuccessful OVITO graphics
  initialization and PyMOL output. The legacy [first](original-1.png) and
  [last](original-5.png) frames both say 0.00 s.
  [378385](378385.log.txt) rendered the XYZ file under Xvfb with GLX.
* [378388](378388.log.txt) installed the exact adapter from 215a2211
  through wheel job 378386. It read the completed replay from 378387.
  [The viewer checks](../../../python/tests/pyviewers.py) obtained
  a five-frame [OVITO GIF](ovito.gif), 800 × 600, and five 400 × 300 PyMOL
  images with nontrivial color content. See the [first](pymol-1.png) and
  [last](pymol-5.png) corrected frames and the [time table](times.csv).
  [#666](https://github.com/LifeWorks/GROOVE/issues/666) uses decimal
  microseconds for labels, keeping the reference function unchanged.
  [Installation records](../viewers/README.md) explain the separate environments.
  The upstream OVITO call is deprecated.

## Installed CLI and Python

* [378386](378386.log.txt) lost the toolchain after changing HOME.
  [#667](https://github.com/LifeWorks/GROOVE/issues/667) retains the original
  RUSTUP_HOME from 117afee7. [378387](378387.log.txt) then completed the
  build, replay and GIF but found a system FFmpeg without libx264.
* [378389](378389.log.txt) found a working encoder in the separate
  [imageio-ffmpeg wheel](codec.sha256) using the
  [job body](encoder.body.sh). The later Qt probe in that same job failed
  to locate the cursor library. PBS 378390 addressed this separately.
* [378391](378391.log.txt) at c75dfc8c verified
  [#668](https://github.com/LifeWorks/GROOVE/issues/668) and
  [the installed workflow](../../../python/tests/pymedia.py).
  The [PDB GIF](movie.gif) contains five 360 × 240 frames at 200 ms each.
  The [XYZ MP4](movie.mp4) decoded to three 360 × 240 frames at 5 fps for
  stride two. The [last XYZ frame](xyz-last.png) shows 1.2 µs. Checks
  inspect dimensions, interval, changing pixels, the missing-encoder
  diagnostic and the original run's files after both conversions.

## Exchange

[JSON](text.simularium) and [binary](binary.simularium) were read back
using JSON and the Simularium binary reader. Both have exact frame numbers,
0, 300, 600, 900 and 1200 ns, and the expected nine points in each frame.
The comparison checks the original serial, molecule and site on each point
and subtracts half the box length from the source coordinates in nm.
The absolute bound is one float32 spacing at 60 nm (about 3.82 × 10⁻⁶ nm)
for storage and translation. Both stored arrays match exactly after float32
conversion. MDAnalysis warns about the synthetic element A. The test uses
positions and names, with no element-based chemistry.
Use pandas 2 in this environment due to
[upstream #106](https://github.com/JohnsonBiophysicsLab/ionerdss/issues/106).

The logs replace installation-specific paths and remove terminal escapes.
All original job files remain under `target/pbs/<job>.bcm11` in the integration
worktree. The PBS stages are `pymedia` and `pyviewers` in
[io05.pbs](../../../pbs/io05.pbs) with the viewer settings in
[io05_media.sh](../../../pbs/io05_media.sh).
