# Shared state changes across spatial owners

[Box](box.tsv) and [sphere](sphere.tsv) jobs 330319 and 330320 use
solver `f5a504b178951c1641a689be6938c583d2a4f82d` and driver
`74e4c044e8a4c3d2a707145876846a23f630dbcb`. Each has two label
schemes, four seeds and 16 segments per scheme and seed. Both partners
B and D can bind A in states L and H. The four products use the same two
free changes, opposite endpoint orders and different release choices.

The 128 segments in each geometry pass the ownership, event, probability,
species, observation, history and merged frame checks. Changes at steps
1, 6 and 9 include a pause, restoration and an immediate second edit.
The layouts include one through four ranks, a two-rank hybrid with two
threads each, changed partitions and load balancing. Each resumed
segment is compared with its corresponding uninterrupted path.

For each geometry and label scheme the four uninterrupted `multi`
paths have 64 associations and 57 releases, including 35 D releases.
Three B releases and three D releases trigger a change. Another 20
changes occur independently. The two label schemes repeat the same
physical controls. These spatial owners have independent random streams.
Results are scoped to point reactions in P9 under
[#101](https://github.com/LifeWorks/GROOVE/issues/101).

At `e9ecf9e`, 330333 reproduced all 192 rows of 319047 and 330334
reproduced all 128 rows of 319207 byte for byte. The respective
[control digests](controls.tsv) identify the unchanged 9gc tables.

See [inputs](../../pbs/domain_partners.py), [commands](../../TESTING.md#shared-point-actions),
[queue](queue.tsv), [choices](scheduling/decisions.tsv)
and [receipts](receipts.tsv).
