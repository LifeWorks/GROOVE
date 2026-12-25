# Activate, suspend and restore an axial point rule

Use the [seven layouts](protocol.md) on seeds 1 and 123.
[363121](363121.log.txt) stopped on a zero capture rate (#441).
After [the compiler correction](../9vm/README.md), [363273](fixed/363273.log.txt)
completed [two same-line paths](fixed/partial.tsv) and stopped on
a request to serialize close independent lines (#444).

[363368](recheck/363368.log.txt) uses solver `190f42c4` and driver
`d5f07b0b`. Its [140 segments](recheck/segments.tsv) cover 560 frames.
After each cut, the one-, two- and four-owner paths agree on IDs,
coordinates, partners, counts, associations and releases. The one-owner
controls have 18 associations and 13 releases. The first four-owner
intervals have 12 cross-owner events, including two simultaneous
axial bonds in a close two-line system. All A and R tracks keep
their transverse coordinates. No axial bond joins different tracks.

The serial controls include 56 comparisons at steps 0, 3, 6 and 10.
Eight starts import all four prefixes from the serial format. Six start
from a representable serial parent and then continue both branches
natively. On those six, the default spacing test rejects each start
on three paths and the activated independent lines explicitly refuse
a serial export. Count these 24 checks once per start.

See the [initial](receipts.tsv), [intermediate](fixed/receipts.tsv)
and [final receipts](recheck/receipts.tsv), with launch variables
in the adjacent queue tables. Replay summaries with [9vo](../9vo/README.md).
