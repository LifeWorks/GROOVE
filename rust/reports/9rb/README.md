# Point contact rates in serial text

[349422, 349425 and 349426](receipts.tsv) ran
`f001776cb83d168f297e482c5a096628725c0db6`. The domain suite passed
67 tests and the [93 grid rows](space.tsv). Serial CI passed 917
tests and the release build passed 798. The suites overlap.

The [rate test](../../tests/gui_pairs.rs) uses the same writer,
an immediate save with the preceding encounter, then another
edit. Rates include a stop, an active change and two almost equal
values. At both cuts the imported native state matches the original,
including RNG, pending encounters and signed counts. The continuation
matches step by step. The test also removes or changes the marker and
resolves an otherwise ambiguous writer with `--cpp-stage 0`.

On the ignored tail of `rMaxLimit`, `PC1 writer source n c0 ...`
identifies the writer, the rate table used by the pending encounters,
their count, and one source channel per encounter in export order.
An unmarked file can be selected by its records or the writer stage.
A table only reconstructed for an intervening encounter cannot identify
a save. Reopening a stopped channel keeps its earlier encounter retired.
This covers soluble point conversions without binding or population
rules. See [both reader directions](../9re/README.md).
