# P11 · Four-point competition

The [protocol](protocol.md) and input were committed at
`2085c6a62f36e0da800266db22d9466429d9f944` before the ensemble.
PBS 317263 stopped in the example build before any seed was sampled
([#149](https://github.com/LifeWorks/GROOVE/issues/149)). The two
hybrid examples now read their fixed-width observations directly.

## Results

PBS 317264 used `140a92e9dfab37fcc771cc323ebacfb349e0ed1c`.
The one-rank, two-rank two-thread and four-rank runs produced identical
[measurements](metrics.tsv) for all 8,192 seeds. The four-rank run
restored both coordinates and history on a new grid at step five.
Each row contains the seed followed by the serial and distributed
measurements in that order. Each measurement consists of ten triples
of A–A, A–R and R–R counts followed by total associations.

All [13 paired intervals](intervals.tsv) fell strictly inside their
prespecified margins. Three A–R differences were positive even at the
lower end of their intervals. The mean over ten steps was 0.11624
serial and 0.13495 distributed, a difference of 0.01871 with interval
[0.00618, 0.03125]. The first and last step differences were 0.01721
and 0.01465. The largest absolute endpoint among the twelve dimer
comparisons was 0.03405 against a margin of 0.06. Cumulative
associations differed by 0.01355 with interval [−0.02070, 0.04780]
against a margin of 0.12.

The result applies to the specified ten-step, four-point competition.
Keep the observed A–R shift visible when extending density, duration
or chemistry. The two algorithms have different streams and proposal
ordering. This test alone cannot attribute the shift to either cause.

Job 317265 restored the original [two-point control](../9cl/protocol.md)
on the same revision. All three sets of 4,096 per-seed measurements
and the seven intervals matched the 9cv results byte for byte.
PBS 317267 checked the archived and raw data at `26c803b`. See the
[replay commands](../../TESTING.md#distributed-competition-ensemble).
The common-revision release regression and scaling run remain separate.
