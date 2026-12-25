# Point writer prefixes and pending batches

PBS [349285–349287](receipts.tsv) checked `fb7202e1f786ad436d5b5877c1b5225c9eca277d`.
The space job passed 67 tests and the [MPI grid](space.tsv).
Serial CI passed 915 and the functional run passed 796, with
overlap between runs. See the [space](349285.log.txt),
[serial](349286.log.txt) and [functional](349287.log.txt) logs.

[Origin tests](../../tests/common/point_origins.rs) cover the
base model, a new rate, and two appended batches. Each of those
writer stages is a separate source. The binary reader matches
the saved version. Text requires the writer stage for prior edits.
The tests also cover an inconsistent text selection and a fixed
batch following stochastic births. The root sends previous rates
and actual starts to owners for edited imports. They apply pending
edits using the same placement logic as a manifest continuation.

See [9qv](../9qv/README.md) for multi-rank placement, changes
in channel availability and hybrid continuation.
