# Native 3D from the installed Linux desktop

[Source 82a8ae85](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd) · [PBS 379261](../jobs/379261.log.txt) · [Run receipt](../jobs/379261.receipt.txt) · [Tutorial](../../../../docs/studio-trajectory.md)

These are unedited X11 captures and exported files from the extracted desktop.
The test account launched an external process in a temporary directory with
spaces and a Greek letter. The workbench received a clean home, empty PATH
and a Mesa display from Xvfb. The [loaded libraries](graphics.txt) and
[headless diagnostic](no-display.txt) describe that environment.
The machine also had tools for building, driving and verifying the application.
On the Bash and Fish display probes, the host XKB compose table logged an
unrecognized `dead_hamza` keysym. Both windows opened and accepted input.
That particular compose sequence was not tested.

## From a model to an observation

The compatibility, upgrade and trajectory cases use separate output folders.
The [test transcript](../jobs/379261.log.txt) records each real window action.
The replay case below has its own continuous run and a two-segment control
from [the same model](../../../tests/fixtures/sites/replay/) and seed 123.

1. The installed workbench opened the [example](screens/welcome.png),
   [edited a copy](screens/editor.png), [checked the input](screens/checked-copy.png),
   [ran it](screens/running.png), [continued it](screens/continued.png) and
   [exported the joined series](screens/joined-export.png).
   The upgrade case opened an [existing 0.7.0 run](screens/previous-restart.png)
   and [continued it with 0.8.0](screens/previous-continued.png).
2. For 3D, the [fixture commands](../../../pbs/trajectory_fixture.sh) used
   `--until 1` and a `finish` continuation. See the [first](inputs/first-counts.dat)
   and [second](inputs/finish-counts.dat) series. The shared endpoint at 0.3 µs
   appears once in the viewer. The unchanged continuous and split runs
   produced identical final checkpoints.
3. Open [Results](screens/results.png), select a run and click **3D**.
   The [unsplit PDB](screens/project.png) reports membership at step 1.
   The split run adds a saved site pair at the same time. In that run the
   test selected [row 2](screens/partner.png) and followed its recorded link
   to [row 1](screens/inspector.png).
4. Compare the [original PDB](inputs/1.pdb) and [pair](inputs/1.json)
   with the [Complex selection](screens/group.png) and the
   [six CSV rows](selected/coordinates.csv). [View settings](selected/view.json)
   include the explicit pair, the 0.5 nm scale and the selected row.
   The [exported PNG](selected/frame.png) contains all three visible molecules.
   The CSV was restricted to two. Its numbers preserve the source PDB precision.
5. See [step 2 on the continuous run](screens/unbound.png). In the split run,
   [seek to 0.9 µs](screens/counts.png) by clicking the trace. Change [orientation](screens/camera.png),
   [playback speed](screens/rate.png) or [window size](screens/compact.png).

![Inspect the recorded pair at step 1](screens/inspector.png)

| Step | Time | Free A(c) | Recorded pair count in the time series | Coordinate evidence |
|---:|---:|---:|---:|---|
| 1 | 0.3 µs | 2 | 1 | [Explicit pair](inputs/1.json) and checkpoint |
| 2 | 0.6 µs | 3 | 0 | [Empty pair list](inputs/2.json) and [snapshot](inputs/2.pdb) |
| 3 | 0.9 µs | 2 | 1 | [Group in the PDB](inputs/3.pdb). No per-site pair record for this frame. |

The count at step 3 provides no site IDs. The viewer reports missing bond
data there. Copying the link from step 1 would imply an unsupported identity.

## Independent checks

- The [readback](../../../pbs/trajectory_verify.py) recomputed the projection
  for row 2 at (549.44, 277.4). XTest clicked (549, 277). It checked both
  projected centers after rotation and pan, the six exported positions,
  the colors at projected points and along the link, and the scale length.
- [Seven state matches](screens/phosphorylated.png) at step 10 agree with the
  [source series](inputs/state-counts.dat). The independent chart selector
  is set to `A(ser~U)` with five observations at 1 µs. The scene shows
  the other seven molecules, `A(ser~P)`. The [CSV](states/coordinates.csv)
  contains 14 rows. See [metadata](states/view.json), [PNG](states/frame.png)
  and a [frame without recorded states](screens/states-absent.png).
- [PBS 379243](../jobs/379243.log.txt) generated seven XYZ frames with the
  released 0.7.0 program. [Step 60](screens/large.png) has a checkpoint.
  At [step 30](screens/large-seek.png) the check compared 65,536 coordinates
  for 32,768 molecules against the source, with exact equality. See the
  [full export](large-frame.png) and [subsequent species selection](screens/new-color.png).
- [Standalone PDB](screens/standalone.png) and [incomplete history](screens/clock.png)
  each have an iteration and unknown physical time. Compare the standalone
  [JSON](loose/view.json) and [CSV](loose/coordinates.csv) with the partial run's
  [JSON](clock-after/view.json) and [CSV](clock-after/coordinates.csv).
- The tutorial commands also opened the new viewer from
  [Bash](screens/bash-launch.png) and [Fish](screens/fish-launch.png).

## Provenance

[PBS 379279](../jobs/379279.log.txt) used stored records, with no new simulation.
The [capture list](captures.tsv) maps each of the 29 screenshots and five
frame exports to a byte-identical image in the original job folder.
The [test list](serial-checks.tsv) pairs the 31 suites from PBS 379266
by target and name with PBS 378845. All 1,115 passing and 63 ignored
entries retain their status. The eight additions exercise trajectory reading.

The [workflow register](contracts.tsv) retains the 44 original criteria,
weights, revisions and jobs from the [0.7.0 ledger](../../studio07/delivery/contracts.tsv).
`changed_listed_files` reports the exact paths from the
[dependency matrix](../../../STUDIO_DEPENDENCY_MATRIX.tsv) affected between
0.7.0 and the program build. The cited checks supplement each earlier
proof. A match in that column alone is insufficient to determine coverage.
The columns `evidence` and `basis` give one representative transcript
entry per workflow where available. X07, P06 and P07 use only previous
evidence for the PBS lifecycle, historical timings and upstream tracking.

Raw files remain in `target/pbs/379261.bcm11/installed/trajectory/`.
Absolute paths in the exported JSON describe the temporary installation
at capture time. The folder after the session-directory prefix is preserved
under `installed/`. The complete large CSV and view record are in
`installed/trajectory/large/`. The source is in
`target/pbs/379243.bcm11/saved/1/DATA/trajectory.xyz`.
