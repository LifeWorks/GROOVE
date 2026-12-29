# One session from a model to a figure

[Build 4f0a7f2f](https://github.com/LifeWorks/GROOVE/commit/4f0a7f2f6e0c54b6ba10b546355226ed92d25074) · PBS [378774](../jobs/378774.log.txt) · [receipt](../jobs/378774.pbs.txt) · [program digests](programs.sha256) · [XTest actions](events) · [action times](interaction.log.txt)

These are full window captures of one release-mode Rust desktop on
Xvfb and Mesa. The driver sends keys, pointer and window events from
a different process. A separate verifier reads the resulting files.
The native process has an empty executable search path and a new home.
The installed bundle has a separate gate. This run uses development
binaries and a fresh copy of the bundled three-particle example.

## 1 · Open and check a copy

[Welcome](../screenshots/welcome.png) → [Open model](../screenshots/open-model.png)
→ [Project](../screenshots/project.png) → [Editor](../screenshots/editor.png).
The editor diagnosed [a zero iteration count](../screenshots/invalid.png).
Undo, change 5 to 7, undo and redo, check the draft and [save a copy](../screenshots/save.png).
The original text [before](original.inp) and the [saved file](model-edited.inp)
differ only in `nItr`. [Template](A.mol) and [coordinates](coords.txt)
are unchanged. A successful input check describes a readable model.

![Input check on the saved file](../screenshots/checked-copy.png)

## 2 · Run with seed 123

Choose the coordinates, first seed 123 and absolute last step 2.
[Inspect the command](../screenshots/preview.png) and start once.
A second F9 produced no duplicate launch. The log records the solver's
compatibility notice. The table contains the initial sample and two
updates. See the [record](receipts/example-runs-001-1.json),
[combined output](receipts/example-runs-001-1.log.txt) and
[first plot](../screenshots/first-chart.png).

![Completed with 2 of 2 steps and the log](../screenshots/completed.png)

## 3 · Continue the saved stream

Continue that run to step 6. The [new record](receipts/example-runs-001-1-part-001.json)
uses the prior checkpoint. Compare the [checkpoint digests](checkpoints.sha256).
The first matches the staged input byte for byte. The continued state,
uninterrupted run and independent seed-123 replay all end at
`e05a4b3f92363b39d78a1c6c75d2aabd7955de4954df00c24e15d731b5bf2363`.
[Join the segments](../screenshots/joined.png) to examine the seven
distinct rows. The original two outputs and both checkpoints remain intact.

![Restart from the selected record](../screenshots/restart.png)

## 4 · Explore three series and export

[Original joined counts](joined/counts.dat.txt) · [CSV](joined/counts.csv)
· [SVG](joined/counts.svg) · [PNG](joined/counts.png) · [source and axes](joined/provenance.json)

Select the three count columns. Both free-site counts coincide, alternating
3 and 2. The bound count alternates 0 and 1. Time runs from 0 to 0.0000018
seconds in the table, displayed as 0 to 1.8 µs. The independently rendered
files retain all seven samples. [Choose formats](../screenshots/joined-export.png)
and check the [export confirmation](../screenshots/joined-files.png).

![Three series on the joined history](../screenshots/joined-chart.png)
![Exported data figure](joined/counts.png)

## 5 · Replicate and recover

The [duplicate stream check](../screenshots/duplicate.png) rejected 0
and 4357. The [two replicas](../screenshots/replicas.png) used 123 and
124 with [saved commands](run-records-1.csv). Replaying the first
replica recovered its exact checkpoint. Two [automatic seeds](../screenshots/automatic.png)
were recorded separately. The [results table](../screenshots/results.png)
supports [run comparison](../screenshots/compare.png),
[mean with sample SD](../screenshots/ensemble.png) and [SEM](../screenshots/sem.png).
The same session verified ten additional projections against the input
tables. [Detailed controls](../analysis/) document those computations.

The [failure](../screenshots/failed.png) used a deliberately invalid
coordinate file. A separate longer input exercised the [active-run warning](../screenshots/close-running.png),
[stop](../screenshots/cancelled.png), a [cancelled record](receipts/long-runs-001-1.json)
and a [subsequent completion](receipts/long-runs-002-1.json). Sample updates
become visible when the solver writes them. An early [running frame](../screenshots/running.png)
still shows the initial sample.

The full raw directory is `target/pbs/378774.bcm11/` on Kodiak. The
[validation driver](../../../pbs/native_validate.py) compares the data
and final states to command-line results. The [figure verifier](../../../pbs/native_plots.py)
independently checks plotted values, units, uncertainty and exports.
