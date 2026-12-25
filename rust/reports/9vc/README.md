# Distributed AC and CB additions during turnover

Use the [protocol](protocol.md). Initial attempts [362257](362257.log.txt)
and [362265](362265.log.txt) exposed [#439](https://github.com/LifeWorks/GROOVE/issues/439)
in the checker. The cluster interpreter requires an explicit length
comparison before zipping the rank tables. See [attempts](receipts.tsv).

Driver `00c9a191` includes that correction and the [signed count
correction](../9vb/README.md). On `5693d2cb`, [362290](fixed/box.tsv)
and [362300](fixed/sphere.tsv) passed 468 segments with 1,260 sampled
frames. All 36 final single-rank segments had retired IDs. Across
layouts there were 36 cross-owner associations, 72 releases and
45 migrations with a bond. These totals count repeated physical
trajectories on different layouts. See [queue](fixed/queue.tsv)
and [receipts](fixed/receipts.tsv).
