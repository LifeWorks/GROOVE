# P11 · Rotation, translation and release

[Protocol](protocol.md) committed at
`1ad7ba2e99761b208636a0e36f0ec4782d285d91` before sampling.
PBS 317859 on `7dda7002a95206c0886c3d9bea22083bbedcad4b`
produced identical [measurements](metrics.tsv) at 1×1, 2×2 and
4×1 ranks and threads. The last layout resumes from shards after
step five on a different grid. All 8,192 paired seeds are included.
The table has the seed, six serial fields and six distributed fields.
The fields are the occupancy bit set (step one in the low bit),
associations, x, y and z bond projections and normalized center
displacement squared. A free final state has zeros for the pose fields.

All [17 intervals](intervals.tsv) were strictly within the registered
margins. Continuous dimers numbered 7,481 serial and 7,486 distributed.
The final dimer probabilities were 0.99072 and 0.98853. The paired
difference was −0.00220 with interval [−0.00696, 0.00257].
The x projection residuals averaged −0.00538 and −0.00062. Their
paired difference was 0.00476 with interval [−0.00766, 0.01718].
The y difference came closest to its margin of 0.04 at
[−0.03360, 0.00888]. The paired translation residual interval was
[−0.04263, 0.03105] against 0.08.

This test covers an isolated two-point system over one microsecond.
Retain the separate [four-point shift](../9dk/README.md) and
[unequal-mass wall and migration controls](../9fa/README.md).
See the [replay commands](../../TESTING.md#distributed-dimer-rotation)
and [generated input digests](inputs.sha256).
