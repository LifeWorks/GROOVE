# Population changes on stateless two-site bodies

[336013](336013.log.txt) reproduced the source and removal parser
failure on a soluble A(c,q) with no states. [336021](336021.log.txt)
accepted the two patterns in either order after [#289](https://github.com/LifeWorks/GROOVE/issues/289).
Tests include an empty population, a full site inventory, rejection
of incomplete and repeated sites, a fresh bound pair and serial
recovery. Keep both [initial](protocol.md) and [ordered](order/protocol.md)
comparisons.

[336077](order/336077.log.txt) pins two differences after release.
For seed 832 at step 2 the old order sampled one birth in place of
three ([#108](https://github.com/LifeWorks/GROOVE/issues/108)).
For seed 123 a removal after three releases selected a different
survivor ([#107](https://github.com/LifeWorks/GROOVE/issues/107)).
At `0d5ad95`, creation follows release and an ordered list records
which free molecule can be removed next. The list is preserved on
resume, including when no site carries a state. Existing three- to
seven-site and surface scheduling remains unchanged. 336087 passed
12 targeted tests, 336100 passed 780 serial tests and 336102 passed
671 overlapping functional tests.

## Direct and serial comparison

All 80 ordered starts passed native splits at steps 2 and 3 and
reimport of Rust's serial export. A fresh match requires equal
species names, time series, random state and final printed coordinates.
Each fresh start contributes two cuts. RX1 required counts a rejected
untagged import. The tracked binary includes the reader fix for
[#287](../9iz/README.md).

| Order and reference | Fresh | C++ to Rust | RX1 required | Rust to C++ |
|---|---:|---:|---:|---:|
| [Initial box 316507](box.tsv) | 16/40 | 20/80 | 42 | 32/80 |
| [Ordered box 316507](order/box.tsv) | 26/40 | 38/80 | 42 | 52/80 |
| [Ordered box 317429](order/diagnostic.tsv) | 26/40 | 38/80 | 42 | 52/80 |
| [Ordered box 335854](order/bridge.tsv) | 26/40 | 38/80 | 42 | 80/80 |
| [Initial sphere 311745](sphere.tsv) | 4/8 | 16/16 | 0 | 8/16 |
| [Ordered sphere 311745](order/sphere.tsv) | 8/8 | 16/16 | 0 | 16/16 |

All 24 box starts with one edit channel match after the change.
The 14 remaining differences involve both creation and removal.
The box counts and random streams match on all 40 starts. Keep the
32 spherical sink controls native and RX1-only under [#232](https://github.com/LifeWorks/GROOVE/issues/232).
The diagnostic 317429 result equals 316507 at both stages.

## Slot reuse

[336139](review/336139.log.txt) compared each whole-body pose at
printed precision for the 16 combined starts. The same tracked
binary ran fresh and from step zero with RX1. The
[160 frames](review/reuse.tsv) distinguish body order from pose.

| C++ start | Same order and poses | Permutation alone | Changed pose set |
|---|---:|---:|---:|
| Fresh | 70 | 18 | 72 |
| Step zero with RX1 | 124 | 36 | 0 |

Each divergence in the set is preceded by a permutation. All 160
tagged streams agree. See [#164](https://github.com/LifeWorks/GROOVE/issues/164).
For each start mode, 76 scheduled XYZ row counts were stale and six
duplicate final samples reordered entire bodies. Retain
[336132](review/336132.log.txt) and its [two last frames](review/336132-frames.xyz.txt).
[#290](https://github.com/LifeWorks/GROOVE/issues/290) corrected the
reader to record the shutdown permutation separately.

## Distributed recovery

[336092](order/336092.log.txt) verified [36 segments](order/turnover.tsv)
and [186 component records](order/turnover_components.tsv).
Both files reproduce 336049 exactly. From six 3-rank cuts at step 7,
[336116](review/336116.log.txt) restored on 1, 2 and 4 ranks. All
18 continuations and 54 subsequent component digests match. 336097
and 336098 reproduced the two [9iw](../9iw/README.md) tables and
the [9iy](../9iy/README.md) standard table.

See [summary](summary.tsv), [owners](order/owners.tsv), [first jobs](receipts.tsv),
[ordered jobs](order/receipts.tsv), [review](review/receipts.tsv)
and [commands](../../TESTING.md#stateless-two-site-turnover).
