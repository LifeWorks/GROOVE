# First attachment on the product of a conversion

[348027](348027.log.txt) ran `2fa07d7e` with driver `45d5e6ac`.
The [six completed rows](anchors.tsv) have [60 recorded states](anchor_events.tsv).
All five near placements of P at seed 123 bind on step two and keep
that bond through step ten. Native saves, serial reimports and returns
of those exports agree. The original step-two file is rejected for
all five near starts. The far control agrees in both directions.

[Stock XYZ](stock.xyz.txt) and [Rust XYZ](rust.xyz.txt) for the
upward start agree through step one. The original point stays at
z = −247 nm but the head vector tilts. The original import reports
[invalid anchored site](import.log.txt) under #376. The seventh
start, P with seed 17, stops with a [placement error](failed.log.txt)
at the [supplied centers](failed.txt), tracked separately in #377.
The [next protocol](../9nq/protocol.md) checks both distances to AP2
and isolates the effect of translation speed.
