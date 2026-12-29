# One session with the installed Linux candidate

[Follow the tutorial](../../../../../docs/studio-tutorial.md) · [All 20 captures](screens/) · [X11 input sequence](events) · [Timed trace](actions.txt) · [Actual output](joined/) · [Job log](../../jobs/378837.log.txt)

PBS 378837 extracted the [0.7.0 build](BUILD.txt) from
[9a1c17c7](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9)
in an independent directory. A real X11 client drove the mapped window
through XTest in Xvfb. The application received a fresh home and an
empty executable search path. The programs under test used the
installed solver. The event observer and verification programs ran
separately. The images are unmodified captures from this job.

## Open, edit and check

The [welcome screen](screens/welcome.png) led to an existing
[model.inp](model.inp) with [A.mol](A.mol) and [coordinates](coords.txt).
[Project](screens/project.png) showed the files. An invalid zero produced
a [location and explanation](screens/invalid.png). The operator sequence
undid that change, applied `nItr = 7`, exercised undo and redo, checked
the draft and saved [model-edited.inp](model-edited.inp). Only the digit
`5` changed in the copy. The original survived unchanged.

![Original model and parameters](screens/editor.png)

![Checked copy with the real compatibility notice](screens/checked-copy.png)

The final step index is 6. Input validation checks the accepted format
and dependencies. The rigid assembly notice about differences from the
historical engine remains visible. This is a software control.

## Run to step 2

[Preview](screens/preview.png) shows the edited deck, explicit seed 123,
the original coordinates and an absolute endpoint of 2. Two start
keystrokes produced one [completed request](receipts/initial.json).
[Solver output](receipts/initial.log.txt) confirms three particles at
step 2. This short run took about 40 ms.

![First segment completed with the recorded input and log](screens/completed.png)

## Restore the state, then join

The **Continue** action selected the checkpoint at step 2. In this
capture the endpoint entry inherits the checked deck's final index of
6. The [receipt](receipts/resume.json) records `native_checkpoint` and
no new seed. The [log](receipts/resume.log.txt) confirms step 6.
The source checkpoint is preserved in the parent.

![Preview of the checkpoint selected for continuation](screens/restart.png)

[Continuation results](screens/continued.png) and [joined results](screens/joined.png)
show distinct directories. Both [receipts](joined/studio-history.json)
travel with the joined history. The [hashes](checkpoints.sha256) show
the same final bytes after continuation, an uninterrupted CLI run, the
first replica, and [exact replay](receipts/replay.json). A separate
[upgrade](upgrade.sha256) restored a 0.6.0 state in 0.7.0 and matched
the original five-sample control at step 4.

## Select fields and export

Each plotted x value is the time in [the exported CSV](joined/counts.csv)
multiplied by one million. Both free-site traces coincide. At 0.3 µs
their values are 2 and 2, and the bound count is 1. There are seven
rows over 0 to 1.8 µs with a single sample at the shared endpoint.

![All three measured fields on the joined time grid](screens/joined-chart.png)

![Selection of the full series and output formats](screens/joined-export.png)

[CSV](joined/counts.csv) · [SVG](joined/counts.svg) · [PNG](joined/counts.png) · [Provenance](joined/provenance.json) · [After writing](screens/joined-files.png) · [Reopening a table](screens/reopen.png)

![The independently rendered file, 1800 pixels wide](joined/counts.png)

## Independent runs and recovery

With identical initial coordinates, [two run records](run-records-1.csv)
give streams 123 and 124. At 0.3 µs the [two individual values](ensemble.csv)
are 2 and 3. The mean is 2.5, sample SD is 0.7071067811865476 and
SEM is 0.5. All rows agree with [the installed public DataFrame](../readback/crosscheck.log.txt).
The earlier seed-123 replay cannot supply a third independent replicate.

![The selected uncertainty measure and two-member ensemble](screens/sem.png)

The separately generated streams [1515892225](receipts/generated-1.json)
and [2660557836](receipts/generated-2.json) had their own initial
placements. Replaying each recorded configuration through the solver
matched. See the [composition distribution](screens/distribution.png)
and [table browser](screens/results.png) for other views.

[Running](screens/running.png) and [close confirmation](screens/close-running.png)
show the separate longer control. It is long enough for the observer to
see progress. A [failed request](receipts/failure.json), a
[user cancellation](receipts/cancelled.json) and a
[successful later run](receipts/recovery.json) have distinct records.
[Cancellation](screens/cancelled.png) leaves the log in place.

[OpenGL check](display.txt) · [Missing display](no-display.txt) · [Graphics objects](graphics.txt) · [Dependency notices](notices.tsv)

Full captures and data stay under
`target/pbs/378837.bcm11/installed/` in the 0.7 worktree. The temporary
paths in the original receipts identify the installed session. Use the
relative files here when reading the archived example.
