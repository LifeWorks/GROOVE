# 9fg · Distributed axial motion, binding and track changes

On `62594513252394385f82a1077dc4af7da790c26c`, 317903 passed 692 checks
and 317904 passed 599 functional checks. These suites overlap. The driver
`b9e201caec20c34c97c882d9ed3312522e27bac7` ran 352 segments in 317906.
317910 reconstructed [the observations](tracks.tsv) from owner files and
317912 replayed the originals on `7e9a8c2f6fb937497b18210cb227e5b8b169e202`.

## Design

All models are reflecting 40 nm cubes with 0.1 µs steps and one site per
point. [The inputs](../../pbs/domain_fibers.py) cover eight arrangements.
The first three use two equal independent lines, separated by 0.25 nm in
y, 0.25 nm in z or 24 nm in y. Only the close controls need
`--independent-fibers`. The fourth puts all four points on one line.
The next two exchange which of A and R is free to move in 3D. The last
two let one bulk point compete for two separate lines in mirror-image
starting arrangements. Each arrangement uses seeds 1, 17, 123 and 832.

Each seed runs six full layouts, one prefix and four continuations
through step 32. These include changing grid, rank and worker counts,
four ranks rebalanced every three steps, one-rank continuation from
four, and both y and z partition boundaries. Totals over all 11 segments
include repeated trajectories. They measure exercised code paths.

## Checks and results

[measure.py](measure.py) checks free and bound motion against independent
draws keyed by seed, step, particle and retry. It checks reflection,
capture, release, first-step probabilities and votes, track coordinates,
partition ownership, event files and all saved histories. Each repeated
step agrees with the one-rank trajectory. Excluding the prescribed y and
z offsets, the three parallel-line trajectories agree exactly, including
their proposal counts and history weights.

| Property | Observations |
| --- | ---: |
| Frames and saved encounter records | 9,056 and 2,678 |
| Free and bound moves | 18,398 and 1,597 |
| Retried groups and stationary groups | 1,366 and 226 |
| Reflections and maximum position error | 313 and 7.1054e−15 nm |
| Proposals, bindings and releases | 1,657, 1,574 and 1,548 |
| Cross-owner bindings and moves of existing dimers across owners | 455 and 119 |
| Cross-owner binding, migration and release within a segment | 57 |
| Soluble point binding a different line after release | 20 and 12 |

The last two controls have 32 changes of track. Bound points retain
their exact transverse coordinates. Distributed releases leave both
points at contact. Serial can shift one endpoint by 1e−9 nm in x.
The distributed random streams and voting differ from serial. See the
[reproduction commands](../../TESTING.md#distributed-axial-trajectories).
These directed trials do not establish statistical agreement or resolve
the older C++ rapid-release differences under #80.
