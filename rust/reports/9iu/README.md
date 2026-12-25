# P10 partitioning for correlated populations

[335738](335738.log.txt) ran the [registered experiment](protocol.md) on
`a2c483b` with driver `ac04ebd`. The separate suites passed 769 serial
tests in 335680, 48 spatial tests and 93 MPI frames in 335682, and 661
functional tests in 335685. The suites overlap.

[All ten segments](digests.tsv) agree within their respective start steps
on poses and sites, bond changes, counts, histograms, final CIF and
transitions. The full runs have 270 associations and 251 releases. The
four continuations have 235 and 225. In the 2 × 2 × 1 grid seven bonded
members other than the anchor were on different owners at step 2 compared
with fixed cells. This is a redistribution. The `migrated_linked` column
counts ordinary movement before repartition and is zero here.

| Layout | Ranks × workers | Peak at step 2 | Average peak / mean load | Steps ms | Repartition ms |
|---|---|---:|---:|---:|---:|
| Fixed | 4 × 1 | 512 | 4.0000 | 82.668 | 0 |
| Marginal | 4 × 1 | 256 | 1.9961 | 59.566 | 1.957 |
| Conditional | 4 × 1 | 128 | 1.0000 | 37.382 | 1.541 |
| Conditional | 4 × 2 | 128 | 1.0000 | 26.867 | 1.444 |
| Conditional | 8 × 1 | 64 | 1.0000 | 31.433 | 1.627 |

The six even-step peaks under marginal cuts were 256, 256, 256, 256,
255 and 254. Both four-rank conditional runs maintained 128, and the
eight-rank run maintained 64. See [summary.tsv](summary.tsv) for all
ten segments. Each timing column sums that metric's maximum across
ranks at each step. The clocks for physical steps and redistribution
are separate. Wait is included in communication. Different maxima can
come from different ranks. These single runs illustrate this population
only. The eight-rank run spent 23.173 ms waiting, compared with 14.767 ms
for four ranks with two threads each. See also the repeated two-node
[9is study](../9is/README.md).

## Restart from Git

[335772](review/335772.log.txt) found a counting error
[#282](https://github.com/LifeWorks/GROOVE/issues/282) in the new archive
check. With only the y axis split the two-rank run uses the original
marginal histogram. Its 206 all-to-all calls include 192 physical calls,
four for loading the checkpoint and ten for five redistributions.
[335793](review/335793.log.txt) with driver `1d65e54` verified all
[450 rank steps](traffic.tsv) and [200 profile rows](calls.tsv) and
reran the four saved tails, comparing six digests per layout.

```bash
python3 -B rust/reports/9iu/check.py | diff -u rust/reports/9iu/summary.tsv -
```

The [PBS commands](../../TESTING.md#conditional-spatial-cuts) rebuild
only from Git. The saved [four shards](restart-2/manifest) include
step 2. Restarts at 1, 2, 4 and 8 ranks begin with a uniform grid.
