# Concurrent compartment transfers and same-side binding

[335882](335882.log.txt) on `42c7d46` used the original 316507
executable and driver `4979e73`. Every [one of 96 starts](groups.tsv)
matched all printed positions, copy counts, and random states. All 96
native continuations and 96 in each serial direction passed. Each
comparison includes all six bodies and all seven sites. Both serial
directions start from the step-3 save. All compared printed coordinate
differences were zero.

[The frame record](group_steps.tsv) keeps the identities O for outside
and I for inside in particle order for both programs. Each trace has
11 frames. All 1,056 Rust frames agree with the 1,056 C++ frames and
the radial checks on centers. There were 72 entries and 83 exits.

| Event | Steps across 96 starts |
|---|---:|
| Two or more transfers in the same direction | 26 |
| Entry and exit in one step | 6 |
| A transfer with a bond present at the end | 92 |
| A transfer and an increase in either product population | 77 |

These groups can overlap. A net increase counts a step only once and
can miss a bond replaced in the same step. The same-side competitors
are separate from the initial crossing candidates. See [9bq](../9bq/README.md)
for later binding by the transferred molecule itself.

[335883](335883.log.txt) repeats the older [32 controls](concurrent.tsv)
with one candidate. The table agrees byte for byte with 335530 from
9ir. Both originally rounded [9cc](../9cc/README.md) returns now agree
exactly. Retain #87 and #167 from their separate geometries. See
[the six groups](summary.tsv), [protocol](protocol.md), [receipts](receipts.tsv)
and [reproduction](../../TESTING.md#concurrent-compartment-transfers).
