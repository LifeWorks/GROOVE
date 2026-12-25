# Reversible contact conflict at step three

[348697](348697.log.txt) finished 55 serial cuts, or 330 distributed
segments, before reaching `many` at seed 1 and step three. The
[serial snapshot](failure/restart.rsdat) contains eight unbound
points after two conversions in one step. [One rank](failure/one.log.txt)
declined the file before any distributed motion.
[348699 and 348701](receipts.tsv) completed 27 coupled-release and
45 variable-population cuts. Retain those controls unchanged.

[The original trajectory](failure/trajectory.xyz.txt) shows A0 and
B5 moving to contact. The second change brings A1 close to B5. The
original filter marked both endpoints of the earlier change busy for
the scan and then skipped those unbound endpoints as obstacles.
The distance between 1 and 5 is **0.822673579723387 nm** with a
1 nm radius. [#395](https://github.com/LifeWorks/GROOVE/issues/395)
tracks the cause. The two changes had opposite signs and canceled in
the [label total](failure/observables_time.dat.txt).

The [fixture](../../tests/fixtures/point_types/crowded) is the exact
model, templates and coordinates used by the failed case. Keep the
solver `ce616c25` and the [driver](../../pbs/rank_state.py) at `9a634163`
for the original result. Repeat the [protocol](protocol.md) and
[9pq checks](../9pq/protocol.md) after the fix.

```bash
qsub -q "$Q" -v REVISION=ce616c256782437627a93f82f3d8fc2a60312e08,DRIVER=9a6341631a8905d6cc788d756f604cf1ec2ed175,POINT_STATE=contact rust/pbs/rank_state.pbs
```
