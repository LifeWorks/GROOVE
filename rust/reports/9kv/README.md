# Sharing a bulk product between conditional two-site rows

At `ed6d6cf5` a second condition on the same active pair can inherit
the first declaration's geometry for a bulk partner with two sites.
Keep the two rates and any catalytic action in each row. The association
can appear in reverse order. Partial geometry and changes to the catalytic
action still fail. See [the protocol](protocol.md).

[345628](short.tsv) and [345641](full.tsv) each match the original
[9ja](../9ja/README.md) table for all 144 starts, including both
directions of transfer with C++, labels, counters, generator state,
coordinates and native restarts. [345636](regions.tsv) matches all
120 intervals of [9jb](../9jb/README.md) with an auxiliary switch while
bound, a later release and changes of rank count.

[Test runs](receipts.tsv) 345624, 345643 and 345644 stopped in the new
test because the requested output omitted the generator file (#323).
`af17b00b` requests that file in every branch of the test.
The [three reruns](review/receipts.tsv) pass 20 rate tests, 809 serial
tests and 699 functional tests with overlapping coverage.
[The table check](check.py) compares the entire files and verifies
the original and corrected logs. See [reproduction](../../TESTING.md#two-site-conditional-geometry).
