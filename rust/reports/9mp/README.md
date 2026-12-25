# Quantifying two consecutive contact projections

[347611 and 347612](reference/receipts.tsv) used `ef7446d9` with driver
`5f9cd0f4` to archive the [slow](reference/slow.zip) and [stopped](reference/stop.zip)
inputs from 347566 and 347568. The two detailed run tables reproduce
[9mo](../9mo/README.md) byte for byte. See the [protocol](protocol.md)
for the exact comparisons and [offline summary](summary.tsv).

All 144 cuts agree on counts, labels, final XYZ and final RNG. All 1,224
intermediate MT records match as well. There are 96 unequal scalar
coordinates over 48 trajectory comparisons. The largest difference
after formatting is 0.000001 nm. The largest final center difference
before formatting is 5.663e-8 nm (rounded up). The one-step reference
center differs by at most 1.369e-11 nm. The second projection amplifies
this. See the [first change](../9mq/README.md) and
[stage measurements](../9mr/protocol.md) for #359.
