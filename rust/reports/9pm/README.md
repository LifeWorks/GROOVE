# Carry dynamic point dimers and free histories into domains

[348648–348650](receipts.tsv) at `ce616c256782437627a93f82f3d8fc2a60312e08`
passed all 61 spatial, 895 serial and 782 release tests, with
overlapping suites. The [93 MPI rows](space.tsv) match
[9ph](../9ph/space.tsv) byte for byte. [9pl](../9pl/README.md) records
the earlier count assertion and #393. Only the test changed.

* Eight original network checkpoints agree with native imports on
  four ranks, and four-to-two-rank restarts preserve the final suffix.
  Both original distances and weights at history-3 are stored on the
  lower endpoint. At partial-5 both A–R and both A–B pairs survive
  the import. The labeled homodimer keeps the correct states through
  release. Fixed links remain outside the dynamic bond model.
* The conversion keeps the last encounter's channel when a contact
  changes state. Root sums the free and contact labels once. Committed
  dimer counts are derived from the owned groups. Test those cases
  separately on MPI. Incoming serial random draws and the serial release
  list order play no role in a new independent stream.

Run on PBS with a currently available queue. The space run needs
16 MPI cores on one node.

```bash
rev=ce616c256782437627a93f82f3d8fc2a60312e08
qsub -q "$Q" -v REVISION="$rev" rust/pbs/space.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/functional.pbs
cmp rust/reports/9ph/space.tsv rust/reports/9pm/space.tsv
```
