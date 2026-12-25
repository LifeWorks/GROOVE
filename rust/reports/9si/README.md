# One-byte agreements on measured point steps

`b51bae39` keeps the single-byte contract of the ordinary traffic meter.
A byte carries two kinds' event flags and a continuation bit. A step
without a change needs one round regardless of the number of types.
The new meter test covers seven kinds and one, three or four rounds.
354713 passed all 68 spatial tests and the MPI example. 354715 passed
927 serial tests and 354717 passed 806 release tests, with overlap.

[354702](354702.log.txt) and [354712](354712.log.txt) reached the first
report. Both stopped when the comparison expected a step-zero sample
with two labels. The [box](box.obs.dat) and [sphere](sphere.obs.dat)
writers correctly start at step one. Preserve these original exits
for [#384](https://github.com/LifeWorks/GROOVE/issues/384) and
[9sj](../9sj/README.md). The unmeasured and measured paths now
accept the same event flags [#416](https://github.com/LifeWorks/GROOVE/issues/416).
