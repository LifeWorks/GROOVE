# Start independent domains with retired and newly allocated IDs

At `6b417b2c8bb021a86810215e0fe6122115548529` rank zero retains the
serial ID allocation cursor, live particle count and named totals.
The 32-byte startup agreement covers model and grid identity, new
seed, absolute time and both population numbers. Reuse the manifest
reader's type ranges. A text checkpoint at a positive step with
possible removals needs RX1 identities. A compacted slot does not
establish the original ID.

[348631–348633](receipts.tsv) passed 59 spatial tests including the
three new origin cases, 892 serial and 780 release tests. The counts
overlap. The [93 existing rows](space.tsv) still agree with the
previous reference. [9pk](../9pk/README.md) checks the real MPI runs.
The new origin does not continue the serial random stream.

```bash
qsub -q "$Q" -v REVISION=6b417b2c8bb021a86810215e0fe6122115548529 rust/pbs/space.pbs
qsub -q "$Q" -v REVISION=6b417b2c8bb021a86810215e0fe6122115548529 rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=6b417b2c8bb021a86810215e0fe6122115548529 rust/pbs/functional.pbs
```
