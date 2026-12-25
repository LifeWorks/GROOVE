# Adding rigid templates after births and losses

Preserve the fixed-parent controls in [9kf](../9kf/README.md) and
[9kg](../9kg/protocol.md). Extend I05 to the case where the parent is
already subject to population changes. Never reassign the IDs of live
or retired bodies. Record the first ID of each new batch at the moment
of insertion, even if no children were born and even if the batch dies
out. An addition file may declare several new types. Its template counts
determine the lengths of the consecutive ranges in that batch.

Exercise multiple additions separated by real steps, immediate resaves,
source stops, loss stops and a final reactivation. Include initial,
newly born and retired members, distinct and shared population labels,
and an empty parent before an addition. Check persistent identity,
type and site states, surviving bonds, monomer order and observations.
Run box and sphere continuations using native snapshots and tagged
serial returns. Cover invalid ranges, wrong prefixes and missing batch
metadata. Keep old layouts unchanged when no variable parent acquired
a template. Preserve the evidence for every earlier branch.

Run distributed tests with changed rank counts, rebalancing and hybrid
workers. Verify per-rank histories and records against the independent
ID ranges. Capture checkpoints before and after multiple additions and
replay the archive without the producer directory. Retain the common
revision and separate the strict serial reference comparisons from
tests of Rust-specific identity metadata.
