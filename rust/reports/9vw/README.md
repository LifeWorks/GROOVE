# Stock control for the four remaining planar frames

The [first attempt](364204.log.txt) stopped before testing a variant
because the stock writer emits an explicit empty state character
on the catalyst (#450). The corrected driver `7188660f` checks
that exact field. [364231](fixed/index.tsv) used the original
reader on all [32 variants](protocol.md). Every one matches the
archived C++ result. The catalyst label stays at two. All differ
from the Rust control with the same maximum error of 2.879839 nm.

The reverse index, catalyst partner list and equal forward and
reverse rate controls did not resolve the disagreement. See the
[receipt](fixed/receipts.tsv), [launch](fixed/queue.tsv) and
[separate selector experiment](../9vx/README.md) for #451.
