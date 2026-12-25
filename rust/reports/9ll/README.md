# P11 compartment transport

[347010](347010.log.txt) used solver and driver `5fae5c6b` with
[the protocol](protocol.md) frozen at `a252a9e0` before launch.
The 8,192 paired seeds produced [22 passing intervals](intervals.tsv).
The largest share of a margin came from A. It changed sides 2.6101
times in serial and 2.5800 times in distributed runs on average.
The paired difference of −0.03015 had an interval of [−0.12081,
0.06051] inside ±0.15 events.

Each of the three runs produced the same uncompressed file, SHA-256
`b42ed6b3d8dc6d7d41f3fa6bdeeec35d50c1a4627f400527b0e44b9aef191550`.
The four-rank trial includes 8,192 shard saves and resumes at step
five. The two-rank trial uses two workers per rank. The comparison
counts each paired seed once.

Each row of the [compressed samples](metrics.tsv.gz) starts with the
seed. Each of the two blocks (serial, distributed) has six decimal
bit masks and six integer representations of f64 squared distances.
Particle order is I, B, C, O, D, A. Bit zero corresponds to step one.
A set bit marks a type different from the initial template. Count
successive flips starting with the known initial state. The driver
independently checks each distributed transfer against the transition
and checks exactly one placement per step.

[Reproduction](../../TESTING.md#spherical-compartment-ensemble) covers
the same sampling code. The [queue](queue.tsv), [receipts](receipts.tsv)
and [input hashes](inputs.sha256) identify the original job. The scope
is ten steps in the sparse six-molecule geometry. Keep the binding
control [9lk](../9lk/README.md), the C++ case #335 and the historical
#208 outcome separate.
