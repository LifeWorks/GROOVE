# Free and catalytic changes at a distributed planar boundary

The solver is `11786abfa2008585e98c8fb5e8cd3e62a95179a9`.
Four A and four B points start in contact on the lower face. A has
two states with separate radii, release probabilities and free rates.
The model tests A on the plane, B on the plane, and both on the plane.
For each geometry, the two observable layouts combine or separate the
change and bond counters. Four seeds and 16 execution segments per
layout exercise 1–4 ranks, hybrid execution, three successive changes
of rate, repartition and changes of grid at steps 1, 6 and 9.

| PBS | Planar types | Segments | Observations on the plane | Soluble observations above it | Free changes | Coupled | Bonds | Breaks |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 330376 | [A](a.tsv) | 128 | [5984](a_plane.tsv) | 3826 | 23 | 12 | 54 | 48 |
| 330377 | [B](b.tsv) | 128 | [5984](b_plane.tsv) | 2652 | 24 | 10 | 52 | 45 |
| 330378 | [Both](ab.tsv) | 128 | [11968](ab_plane.tsv) | 0 | 24 | 11 | 64 | 58 |

The observation counts include repeated frames and restarts. The last
four columns use only the four uninterrupted one-rank trajectories
with separate labels per geometry. Each geometry has 1,496 frame
observations across the grid. The [driver](../../pbs/domain_planar_actions.py)
checks confinement and requires actual motion away from the face by
the soluble population. The [replay](../../pbs/domain_coupled.py)
recomputes the release and free-state draws, counts, checkpoint shard
contents and event order. For each label layout it compares the same
history on multiple grids. The independent distributed streams differ
from the serial streams tested in [9ib](../9ib/README.md).

Use the [commands](../../TESTING.md#distributed-planar-state-changes),
[queue record](queue.tsv), [scheduler readings](scheduling/decisions.tsv)
and [receipts](receipts.tsv) to repeat this suite.
