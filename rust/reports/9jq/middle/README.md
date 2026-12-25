# Ten completed transfers

[344621](344621.log.txt) read [ten completed cases](returns.tsv) from
336508, including all three [earlier returns](../early/README.md).
The 1,046 calls include 1,034 at k = 250,000 and 12 at k = 2,500,000.
All ten count sequences, final coordinate files and 70 subsequent
generator states agree with the Rust targets. The corresponding
[concurrent snapshot](integrals.tsv) contains 279 additional rows.

[344663](review/344663.log.txt) used only Git at `123e12cd` and
verified both archives and all three tables. This is a cumulative
checkpoint of the 16-case series.

```bash
qsub -q "$QUEUE" -v REVISION=123e12cdedc7f1829ae7e20c2f18c7c2d3a0991f,ROW_ARCHIVE=middle rust/pbs/plane_finished.pbs
```
