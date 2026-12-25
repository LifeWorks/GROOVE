# Independent distributed trajectories from serial files

[348620](receipts.tsv) used solver `de7a4dcc` with corrected driver
`b913a9f7` under the original [9pb protocol](../9pb/protocol.md).
Keep the [first build failure](../9pb/README.md) under #390.

* All [22 original cuts](../9ou/direct.tsv) entered at the expected
  absolute step with all 108 particle IDs, positions and states.
  One rank and two hybrid ranks read the original file directly.
  Four ranks read the native snapshot exported at that cut.
* [176 segments](regions.tsv) cover 846 frames. The per-step owner
  check recorded 668 changes of owner at stock rates and 614 at
  accelerated rates, including the effect of repartitioning. The
  66 manifest returns at four, two and one rank all agreed on poses,
  states, counts and histograms. All matched the corresponding particle
  rows of the original uninterrupted distributed run at seed 19.
* Seed 53 kept all initial conditions and changed the next frame for
  all 20 positive-length continuations. [132 reference frames](frames.tsv)
  include 1,679 state changes in the accelerated series. The suffixes
  overlap and start at different historical origins. These totals
  cannot estimate rates.

The GSL files reproduce only the serial cuts. Distributed runs explicitly
start new streams. Use [9oy](../9oy/README.md) for deterministic layout
changes. To repeat, use four free MPI cores on one node.

```bash
python3 -B rust/reports/9pc/check.py | diff -u rust/reports/9pc/summary.tsv -
qsub -q "$Q" -v REVISION=de7a4dcc2667924d825f2eafcafc827ab5bed972,DRIVER=b913a9f77ccb846261c6f69311ef0c108aa33e54 rust/pbs/rank_regions.pbs
```
