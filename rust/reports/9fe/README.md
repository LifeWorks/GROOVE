# P10 · Point output after dimensional and rotational changes

Revision `8c31e49c55accf602c9e8e0858795d970b59e803`.
Each row compares dense trajectories against sampling every seventh
update. Both write a complete association and dissociation log with
the deciding owner and the original reactant ordering. Repeated
configurations, restarts and variants contribute separate observations.

| PBS | Configuration | Paired runs | Dense frames | Sparse frames | Changes | Between samples |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 317878 | [Mixed](combined-sparse.tsv) | 48 | 1,164 | 228 | 300 | 264 |
| 317879 | [Flat](flat-sparse.tsv) | 80 | 1,940 | 380 | 1,480 | 1,312 |
| 317880 | [Rotating](rotation-sparse.tsv) | 80 | 1,940 | 380 | 2,152 | 1,816 |
| 317881 | [Bulk](bulk-sparse.tsv) | 96 | 2,328 | 456 | 2,599 | 2,203 |
| Total | All inputs | 304 | 7,372 | 1,444 | 6,531 | 5,595 |

The four jobs cover 2,500 restart manifests, 4,180 rank-local complex
snapshots and 2,431 dimer records in the dense runs. The original
bulk control includes five canceled releases. Per-rank copy counts,
histograms, labeled observables, CIF centers and bond changes were
checked against the full particle graphs. The public merger and the
stitched data agree at the restart boundaries, including a zero-step
restart and output-disabled runs. Empty ranks still contributed
files at the requested cadence.

Each family has output, event, sparse, snapshot and joined-table
summaries. [Digests](tables.sha256) cover all 20 tables.
PBS 317889 replayed the file comparisons including the complete event
logs and rank-local snapshots. See the [commands](../../TESTING.md#distributed-planar-and-mixed-point-pairs).
