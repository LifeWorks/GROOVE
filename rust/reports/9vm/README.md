# Zero capture rates on a track

[363121](../9vk/363121.log.txt) exposed #441. With intrinsic
`onRate3Dka = 0`, an axial or mixed point pair must still be able
to release. Solver `190f42c4` admits the explicit zero, leaves the
positive-radius and intrinsic-rate checks in place and retains the
existing check for a positive rate lost during conversion. No capture
occurs at zero. A later edit can reactivate the same pair.

[Serial CI](363256.log.txt) passed 956 tests and [release](363265.log.txt)
passed 835. The [restart test](../../tests/rate_restart.rs) covers an
initial zero, prior encounters and bound pairs in both geometries,
including serial exchange. See [receipts](receipts.tsv),
[launches](queue.tsv) and the [distributed outcome](../9vk/README.md).
