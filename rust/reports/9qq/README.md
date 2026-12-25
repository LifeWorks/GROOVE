# Receive a rigid prefix and apply its remaining edits

`a9b99782` teaches the receiving domains to select the same model
prefix as a manifest, distribute the saved components and apply only
outstanding edits. Native imports use the stored writer. Text imports
use the existing stage matching and optional `--cpp-stage`. Pending
batches use the distributed placement stream. Point sources still
reject these options.

[349255, 349256 and 349259](receipts.tsv) stopped in the space
suite with 53 passes and 13 failures. The test team still accepted
only the previous startup message. [#399](https://github.com/LifeWorks/GROOVE/issues/399)
tracks the test change at `bddea2cb`. [349262, 349263 and 349264](retest/receipts.tsv)
then passed 66 spatial tests and the [grid checks](retest/space.tsv),
914 serial tests and 795 release tests. These sets overlap.

[CLI cases](../../tests/common/assembly_origins.rs) compare the
four final shards and manifest from each direct import with the
manifest path. Each source contains either the original models or
the first rate change and first batch. [Rate-only cases](../../tests/common/assembly_domains.rs)
compare a contact that survives both edits and a disabled contact
through ten steps. The [MPI controls](../9qr/README.md) also decode
live history and transition records after repartitioning.
