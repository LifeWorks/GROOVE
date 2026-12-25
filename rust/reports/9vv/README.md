# Owner comparison after the serial recovery correction

[364129](bulk.tsv) and [364131](plane.tsv) repeat [9vq](../9vq/README.md)
using `5137d8e6` with the same driver `cd85e714`.
Both [receipts](receipts.tsv) are successful. The 352 owner
segments and 1,440 frames preserve all position, state, count and
label digests and the same summary values. The serial end snapshot
digest changes for six bulk and four plane starts, repeated in
the eleven owner rows per start. See [variables](queue.tsv).

Run `python3 -B rust/reports/9vv/check.py` to verify these observations
and the [44 recovered frames](../9vu/README.md) against the initial
protocol including the remaining four strict differences.
