# Live restart from historical NRAM4 states after the mobility correction

The five replays in [9kq](../9kq/decisions.tsv) stopped after import
when the regenerated contact histories changed (#325). Keep those
results. [Five controls](prior/receipts.tsv) on `7e9a2ced` recovered
the old expectations. The [next revision](capture/receipts.tsv)
`3822f901` enabled reconstruction of the previous mobility for free
sites in a component that just acquired a bond (#309). All counts,
coordinates, observations, events and restart inputs remain subject
to the original comparisons.

[The fifth solver](review/receipts.tsv) reproduced all 666 step records
from the same historical cuts at the new expectations. Both the
original and corrected counts and digests appear in each [table](capture/steps).
The incoming cut always uses its original contacts.

| Run | Steps | Changed steps | Added contact records |
|---|---:|---:|---:|
| Fresh multi-site turnover | 310 | 84 | 1,307 |
| Fresh with rate changes | 240 | 38 | 450 |
| Fresh catalytic | 1,116 | 645 | 10,107 |
| Historical turnover | 90 | 18 | 822 |
| Historical rate changes | 108 | 48 | 912 |
| After the join fix, multi-site | 90 | 12 | 786 |
| After the join fix, two-site | 54 | 15 | 855 |
| After the join fix, catalytic | 324 | 167 | 3,321 |

Counts include repeated layouts. Fresh two-site evidence is in
[9ku](../9ku/README.md). Among the 108 rate intervals, 26 retained
counts and four history identities also changed. The physical output
digests are unchanged. [346797](audit/346797.log.txt) checked the raw
states of every changed frame against both versions. Every member,
pose, state, visit order, link and counter agrees. Every existing
contact and its values persist. Added contacts refer to free sites.
The [1,027 differences](audit/effects.tsv) are indexed by case, run
and step. [346804](replay/346804.log.txt) repeated the comparison using
only Git, verifying 7,510 input files from 5,043 distinct payloads.
See [reproduction](../../TESTING.md#worker-checkpoints-and-mobility).
