# Variable populations at a distributed origin

[348637](receipts.tsv) used `6b417b2c` and driver `a53cf32b` with the
[original cases](../9pi/protocol.md). [#391](../9pi/README.md) corrects
the reader for the checksum before RX1 fields. [#392](../9pj/README.md)
distinguishes the initial sample from each advance. The first frame
of a positive-length segment has no new manifest. Every advance,
including the final step, has an NRDM4 manifest.

* [180 segments](origins.tsv) cover 36 serial cuts, 876 output frames
  and 696 advances. One and four MPI ranks from native and two hybrid
  ranks from serial text agree at every common step. All 72 restarts
  from an intermediate manifest match the continued trajectory,
  including repartition from four to two workers.
* [204 population rows](populations.tsv) record the direct trajectory
  once per cut, including its starting sample. There were 334 births
  and 369 removals after those cuts. All retired IDs stayed retired.
  The empty model kept cursor 3. Named totals include the serial
  prefix once, even when the same label counts both source and sink.
  Histories with different cuts overlap. Do not pool them as draws.
* During the job, compare every ID, position, type, state, label,
  allocation cursor and event set directly. The [offline check](check.py)
  verifies layout digests, reconstructs changes from live ID sets and
  recounts the labels. No serial random continuation is assumed.

Choose a queue with four available MPI cores on one node.

```bash
python3 -B rust/reports/9pk/check.py | diff -u rust/reports/9pk/summary.tsv -
qsub -q "$Q" -v REVISION=6b417b2c8bb021a86810215e0fe6122115548529,DRIVER=a53cf32b1b958ac896d55651b367152841f05f16 rust/pbs/rank_populations.pbs
```
