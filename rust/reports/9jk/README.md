# Mixed RX1 handoff in serial C++

At `fe897a4` the serial C++ reader keeps RX1 on mixed soluble rigid
restarts and remaps the monomer list of each template (#295).
[336308](336308.log.txt) checked the two fixed IDs and the marker
in 576 subsequent checkpoints per build. All [9jj](../9jj/README.md)
fresh, native and import decisions are unchanged.

| Build | Prior returns | New returns | Same IDs throughout | Same generator throughout |
|---|---:|---:|---:|---:|
| [Tracked](standard_cuts.tsv) | 49/96 | 50/96 | 55/96 | 51/96 |
| [Temporary #105 and #106 diagnostics](diagnostic_cuts.tsv) | 49/96 | 51/96 | 56/96 | 51/96 |

Both builds gained seed 17, cut 6 for C with replacement. The
diagnostic also gained seed 17, cut 6 for B with selective loss.
Every originally matching return still matches. Both builds match
all 48 cuts with only one population rule. Keep the remaining
replacement and state-selection differences open, including #164.
RX1 retains the ID sequence across a cut. Later sampling and reuse
of vacant positions can still differ.

[336309](336309.log.txt) reproduced all four [single-template
tables](../9iz/README.md) byte for byte. See the
[protocol](protocol.md), [summary](summary.tsv),
[receipts](receipts.tsv) and [reproduction](../../TESTING.md#mixed-soluble-turnover).
