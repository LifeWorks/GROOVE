# Newly enabled owner contact and two-rank exchange

PBS 361961 and 361973 on `366f9aad` used [the delayed AB rule](../9ux/protocol.md).
The [box](box.tsv) and [sphere](sphere.tsv) tables contain 468 segments
and 1,260 frames. All eighteen step-zero additions formed AB at step
one with A site zero bound to B site one. The four-rank layouts
recorded 18 cross-owner formations and all released. Delaying the
addition to step one left the earlier contact absent.

The [summary](summary.tsv) includes the original AB controls
[9uv](../9uv/README.md) and [9uw](../9uw/README.md). Across both
panels it covers 216 serial paths with 1,512 native returns,
1,512 Rust reads of exported text, 648 C++ returns and 72 distributed
paths with 936 segments. The paired segments compare seven outputs,
including complexes, transitions and the merged positions.
See the [queue](queue.tsv) and [receipts](receipts.tsv).

```sh
python3 -B rust/reports/9uy/check.py | diff -u rust/reports/9uy/summary.tsv -
```
