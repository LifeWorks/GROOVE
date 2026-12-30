# Installed GROOVE 0.9.0 on Linux x86-64

[Candidate source](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab) · [Desktop log](../jobs/379516.log.txt) · [Playback script](../../../../rust/pbs/modeling_x11.sh) · [User instructions](../../../../docs/studio-model-projects.md)

## What was checked

[PBS 379542](../jobs/379542.log.txt) reconciled these records against
the original files, the v0.8.0 acceptance table and the immutable build.

- [26 original screenshots and SHA256 values](captures.tsv).
- [Version-to-version test comparison](serial-checks.tsv). In 32 suites,
  all 1,123 previously passing tests still passed, the same 63 remained
  ignored and six new tests passed. The ignored tests do not count as passes.
- [44 original contracts](contracts.tsv) with their original criteria,
  weights, source revisions and job IDs. Current results supplement 41.
  X07, P06 and P07 carry their earlier evidence for the unchanged scheduler
  lifecycle, past performance measurements and upstream reference tracking.
- [12 installed integration cases](cases.tsv) and
  [the native, Qt, Python and CLI comparison](crosscheck.log.txt).

## Move one model and run it

PBS 379516 unpacked the desktop archive outside the checkout under
`GROOVE Studio β`. An XTest driver sent events to actual X11 windows,
with a fresh home and an empty executable search path for the desktop.
The driver used Xvfb and software OpenGL. The test host still provided
its system libraries. The [loader record](graphics.txt),
[display probe](display.txt) and [no-display diagnostic](no-display.txt)
show the boundary of this installation.

| Step | Action | Window from the installed application |
|---|---|---|
| 1 | Browse the supplied replay example. | [Welcome](screens/example/installed-welcome.png) · [Model](screens/example/installed-editor.png) |
| 2 | Change `nItr` from 5 to 7 and press F4. | [Check the draft](screens/launch/checked-draft.png) |
| 3 | Press Alt+J and include `coords.txt`. Save one [portable JSON](model.groove.json). Undo the draft edit in the source model. | [Save](screens/launch/save-snapshot.png) |
| 4 | Copy only the JSON into `new machine β`. Reopen the file and approve the new directory. | [Review](screens/launch/restore-snapshot.png) |
| 5 | Press F4 and Alt+G. Select site `c` on template A. | [Template geometry](screens/launch/restored-geometry.png) |
| 6 | Choose seed 123. Review the command with F8 and run with F9. | [Run](screens/launch/snapshot-run.png) |
| 7 | Read the series. Use Alt+7 and Right to inspect the next recorded frame. | [Results](screens/launch/snapshot-result.png) · [Recorded frame](screens/launch/snapshot-frame.png) |

[First session events](prepare.log.txt) · [Second session events](restore.log.txt) · [Completed run record](run.json) · [Unrounded copy numbers](copy_numbers_time.csv) · [All 23 output digests](snapshot.sha256)

The source files retained their original bytes. The second session ran in
a separate path on the same host. Its restored input matched the CLI
edit. All 23 scientific outputs matched a direct CLI run with the same
coordinates and seed, including the checkpoint. The file
`copy_numbers_time.csv` retains the bytes of `DATA/copy_numbers_time.dat`.
The seven samples span 0 to 1.8 µs. At each sample, free `A(c)` plus
the bound count equals 3. The same relation holds for `A(q)`.

The unedited [CLI snapshot](cli.json) and [base wheel snapshot](python.json)
come from the installed examples in PBS 379536. The desktop draft differs
only in the iteration count. These snapshots store editable starting
conditions. To continue an existing random stream, keep the run directory
and checkpoint.

## Other checks on the same desktop

- [Template view](screens/geometry/template.png), [camera](screens/geometry/rotated.png),
  [edited site](screens/geometry/draft-geometry.png) and [small window](screens/geometry/small-template.png).
- [Running](screens/interaction/running.png), [cancelled](screens/interaction/cancelled.png),
  [replicas](screens/interaction/replicas.png), [ensemble](screens/interaction/ensemble.png)
  and [export](screens/interaction/exported.png).
- [Resume a 0.8.0 run](screens/upgrade/previous-restart.png) and [joined history](screens/upgrade/previous-joined.png).
  The [three digests](restart.sha256) compare the continuation with continuous runs from both versions.
- [Recorded frame inspector](screens/trajectory/inspector.png) and [large frame](screens/trajectory/large-seek.png).
  The latter used the existing 65,536-entry fixture, separately from the small replay example.
