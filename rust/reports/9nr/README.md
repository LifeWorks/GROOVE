# Retaining mixed and planar displacement counts

On `ae2e2cc3`, [348034](348034.log.txt) passed 34 plane tests.
[348038 and 348039](ci/receipts.tsv) passed 869 serial and 757
functional tests, with overlap. The [directed case](../../tests/coupled/plane_rates.rs)
sets different nonzero values for the bulk, mixed and planar fields.
It checks their order across rate edits, the serial restart, the
native restart and the pair table. See [v51](../../CHECKPOINT_MATRIX.md).

[348035 to 348037](review/receipts.tsv) repeated the 162 starts
of [9nq](../9nq/README.md). [check.py](check.py) requires exact
events and every field except the 20 previously rejected imports.
All 20 can now be read. Three give identical continuations and 17
have different copies. The [slow group](review/slow.tsv) still has
15 rejected site orientations and two other copy differences.
The two faster groups remain exact. See [9ns](../9ns/README.md)
for an immediate export of the imported counters, independent of
later changes to the state. Keep #376 and #379 open for comparison.
