# Same-revision evidence for P0–P11 and Issue 101

[374483](374483.log.txt) collected the results below for
[7a1c86ea](https://github.com/LifeWorks/GROOVE/commit/7a1c86ea24b90a72f7442249af3c839e76d18c6e).
The [collector](verify.py) uses the job IDs and SHA-256 values in the
[9va inventory](../9va/tables.tsv). Its own revision is `6ac9aae2`.
The [source list](source.sha256), [scheduling](scheduling/),
[receipts](receipts.tsv) and [producer arguments](selected/queue.tsv)
distinguish the review from the simulations. The 33 copied tables are
byte-identical to the respective producer files. A second pass reads
the published tables without the PBS directories.

## Deterministic references

| Stage | PBS and direct checks | Scope and limitations |
|---|---|---|
| P0 | 373644 ran [23 inputs](selected/suite.tsv) with the original populations through step 10, compared serial and four MPI ranks and returned from two ranks at step 3. 373683 ran [66 of 68 secondary entries](selected/secondary.tsv). Sixty-five advanced twice. One finished after a single advance at its declared endpoint ([#573](../9acd/README.md)). 374164 checked [92 continuations](selected/continuation.tsv) from step 97 to 200 on seeds 1, 17, 123 and 4096. | The short runs check execution and replay. They establish neither long-time equilibrium nor equivalence of arbitrary parameter combinations. The secondary set includes 55 fresh cases, five additions and six explicit configurations. Two input exceptions are documented below. |
| P1 | 373645 ran the offline serial build. 373466 and 373631 rebuilt the MPI and Rayon packages. Both [archive digests](selected/packages.sha256) match their producer logs. | See [build and installation](../../README.md) for optional dependencies. |
| P2 | 373355 serial tests, 373366 geometry and 373581 [36 candidate batches](selected/candidates.tsv) test movement, cutoff and encounter ordering. | Deterministic paths retain the serial MT19937 draw order and event resolution. |
| P3 | 373483 produced [75 identical results within 25 groups](selected/rayon.tsv). 373592 supplied [14 worker-count restarts](selected/restarts.tsv) across 1, 2, 4, 8, 16, 32 and 64 threads. 373675 checked the [48 segments](selected/chain.tsv) of the restart chain. | See 373667 for the timing and restart review. |
| P4 | 373592 on gpu015, [EPYC 9655](selected/cpu.txt), 65,536 particles, [five blocks](selected/thread_runs.tsv) per layout. At 64 threads [search](selected/threads.tsv) reached 3.669× the serial speed at 5.73% efficiency. Motion reached 0.993×. | Search scales unevenly. Ordered motion sees little benefit on this host. |
| P5 | 373615 [448 contests](selected/contests.tsv), 373625 [162 edit records](selected/edits.tsv), 373647 [107 ownership rows](selected/migration.tsv) and [40 event rows](selected/events.tsv). | Deterministic execution retains global coordination. See [legacy MPI](../../mpi/LEGACY_ENTRY.md) for the distinct file entry points and limitations. |
| P6 | 373591 compared [21 hybrid returns](selected/hybrid.tsv) across seven cases and seven returns to pure MPI. 373757 ran [two nodes](selected/hybrid_nodes.tsv) with two threads per process. 374030 ran [nine fixed-budget timings](selected/hybrid_scale.tsv) with one common digest. | The 65,536-particle, 48-step medians on n100 for 1×4, 2×2 and 4×1 ranks × threads are 1.29, 1.28 and 1.19 s. No claim of linear scaling. |

The [suite driver](../../pbs/suite.pbs) and [secondary records](selected/secondary.tsv)
retain input-specific options. The supplied clathrin pioneer macro-rate
case needs the matching pip2 definition. Even with that definition its
shared product requests incompatible release rates of 10.001708 and
11.018050. Retain the rejection and the independent evidence in
[#529](https://github.com/LifeWorks/GROOVE/issues/529) and
[#530](https://github.com/LifeWorks/GROOVE/issues/530). The isolated
gagLatticeRemodeling `newRates.inp` is an update requiring a matching
base and checkpoint. See [9aaw](../9aaw/README.md) and
[#459](https://github.com/LifeWorks/GROOVE/issues/459).
An exit of zero from the classification driver does not count a blocked
input as a successful run.

374191 read [253,028 atoms](selected/downstream.tsv) from the 92 returns.
374166 retains the [stock duplicate records](selected/comparison.tsv)
under #8. 374193 checked [368 PSF segments](selected/psf.tsv) and
[3,456 equal files](selected/segments.tsv). Eighteen historical checkpoint
digests changed. The [45 weights](selected/weights.tsv) follow the
other-site encounter correction in #172. Each of the [ten affected
paths](selected/pivots.tsv) matches its respective parent and corrected
build. The direct run and both old and new resumptions agree at step 400.

## Distributed Open MPI checklist

Use [the explicit distributed option](../../mpi/README.md) for supported
models. It has its own random streams. Unsupported combinations return
an error. Serial, Rayon, deterministic MPI and deterministic hybrid mode
remain the exact-order references.

### P7 — Neighbor contract

[Exchange::neighbors](../../src/distributed.rs) accepts one outgoing
item per directed peer, omits empty payloads, requires empty ranks to
participate and returns messages in source order. Invalid or repeated
peers and failed rounds propagate errors. The [Open MPI implementation](../../mpi/src/transport.rs)
routes variable payloads using collective length and data exchange.
Sparse application traffic still has collective routing costs.
373579 passed the two transport tests and [42 rank rounds](selected/neighbors.tsv)
on 1, 2 and 4 ranks, including empty and directed exchanges. The
[idle route profile](selected/idle.tsv) includes all seven participants.
P0, P1 and P3 supply the companion build and deterministic restart checks.

### P8 — Geometry and ownership

The [space partition](../../src/distributed/space.rs) assigns groups to
owners and exchanges nearby ghosts. 373366 passed 75 tests and compared
[93 rank frames](selected/space.tsv) across 1, 2, 4, 8 and 16 ranks with
an independent serial snapshot construction. Fifteen snapshots include
29 empty rank frames and 65 unique contacts. The [geometry protocol](../9ci/README.md)
covers face, edge and corner crossings, long bodies, rotation,
multi-domain displacement and stale ghost removal with prescribed moves.
373484 adds rigid regions. P9 and P11 exercise actual sampled motion.

### P9 — Decisions, competing events and migration

[Point owners](../../src/distributed/space/dynamics.rs) calculate
probabilities, exchange endpoint votes and apply mutual choices locally.
[Assembly owners](../../src/distributed/space/assemblies.rs) handle
supported rigid components. Routine decisions require neither the full
graph on rank zero nor central arbitration. SplitMix64 keys use the seed,
absolute step, physical IDs and channel. A retry supplies the motion
sub-index. The smallest member identifies a body. Encounter history
travels with the lower ID. Recovering the step, seed, IDs and histories
therefore preserves streams across migrations and changes of rank count.

373604 ran [16 continuous trajectories](selected/domains.tsv) on four
seeds. The [frame checker](../../pbs/domains.py) checks unique ownership,
reciprocal bonds, conservation and event changes over 528 frames.
All 12 multi-rank paths exhibit binding across a partition, migration and
release with refreshed ghosts. 374089 covers rate changes, 374109 and
374111 component clocks, and 374118 and 374132 turnover and archive
recovery. These cases supplement the reversible trajectory. See the
[producer and outcome list](../9va/outcomes.tsv).

### P10 — Communication, balance and sharded I/O

373618 recorded [21 rank totals](selected/traffic.tsv),
[phase and wait times](selected/exchange.tsv) and
[105 collective records](selected/collectives.tsv). The [independent
verifier](../9cv/exchange.py) summed 395 rank steps from the retained
blocking and profiled files, with 4,228 all-to-all calls, 662 allgathers
and 1,430 idle routes. The monitored runs have no gather or broadcast
calls. Initialization, routing and agreement still involve collectives.
The [79 paired files](selected/paired.tsv) cover local output, merged
views, checkpoint shards and manifests. The step-3 restart follows
migration and covers empty partitions. Continuation on the original
two ranks and on four, one and hybrid ranks agrees at step 32.

The clustered free model moves from 512 on one rank to 128, 128, 127
and 129. For a correlated reactive population 373499 gives
[peak load ratios](../9va/balance/summary.tsv) of 4.0000 fixed, 1.9961
marginal and 1.0000 conditional on four ranks. The conditional split
reduced the reported step total from 50.350 to 22.696 ms, including
1.175 ms of partition work. All three retain 270 joins and 251 releases.

[374480](374480.log.txt) stopped at the 9cu traffic comparison (#572).
The [original input manifest](initial.sha256) and failure are retained.
All 37 files already extracted matched the corresponding files in
374483. The original comparison predates [#396](https://github.com/LifeWorks/GROOVE/issues/396),
which sent selected IDs and tags in the first trial halo. Its traffic
effects were measured in [349502](../9rd/README.md). Byte totals alone
cannot separate all protocol effects. [The additional check](traffic_history.py)
requires the original control to match 348763, the registered 9sb
reference to match 349397 and the exact [21 deltas](../9rd/bytes.tsv)
from 349502, including seven increases totaling 144 bytes. It then
requires every non-clock field of 373618 to match the registered reference.
The original comparison remains the default. No simulation or reference
was replaced.

### P11 — Science and scaling

The [point protocol](../9cl/protocol.md) specifies 4,096 seeds per
condition, the paired intervals and margins before sampling. Diffusion,
association, occupancy and the final monomer/dimer distribution pass
[7/7](selected/physics.tsv) in 373566. The [15 protocol results](../9va/statistics.tsv)
include 275/276 in their registered intervals. The 14 compatibility
rows in 9nl repeat 9nj, leaving 261/262 distinct checks. Preserve the
[original 27/28](selected/planes.tsv) and [independent 21/21](selected/lateral.tsv)
for 373590 and 373734. The paired mixed free-R interval
[−0.084770368, 0.013702615] exceeded the original ±0.08 margin.
The [independent reconstruction and ruling](../9ww/README.md)
found the correct draw sequence and scale, and the independent interval
[−0.015609208, 0.018580379] falls inside that same margin.
No seed or threshold changed. The earlier interval remains a failed
equivalence test. The independent evidence supports physical acceptance.

Each [free](selected/scaling.tsv), [rigid](../9va/rigid/summary.tsv)
and [reactive](../9va/reactive/summary.tsv) series used 36 launches,
three repeats, 1, 2 and 4 ranks and 1 or 2 threads. PBS 373564, 373353
and 373527 used [n048 and n049](selected/hardware.txt), AMD EPYC 7662.
The four-rank layout spans both hosts. Check the [84 binding records](selected/affinity.tsv)
and the [rigid](../9va/rigid/) and [reactive](../9va/reactive/) allocation,
binding, placement, per-rank, collective and step files. Speeds use one
rank at the same thread count. Strong efficiency divides speed by rank
count. Weak efficiency divides the one-rank time by the time at fixed
work per rank.

| Four ranks | Threads | Strong / weak N | Strong median ms | Speed | Strong efficiency | Communication | Peak / ideal | Weak median ms | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Free | 1 | 8192 / 16384 | 42.597 | 3.3393 | 83.48% | 14.75% | 1.0115 | 80.507 | 86.76% |
| Free | 2 | 8192 / 16384 | 38.075 | 3.0681 | 76.70% | 20.69% | 1.0115 | 70.704 | 83.40% |
| Rigid | 1 | 1024 / 2048 | 119.060 | 2.0517 | 51.29% | 79.139% | 1.2734 | 178.408 | 67.09% |
| Rigid | 2 | 1024 / 2048 | 92.929 | 1.7552 | 43.88% | 47.361% | 1.2734 | 136.269 | 60.92% |
| Reactive | 1 | 2048 / 4096 | 325.967 | 2.4289 | 60.72% | 22.259% | 1.0430 | 555.018 | 60.96% |
| Reactive | 2 | 2048 / 4096 | 278.370 | 2.4553 | 61.38% | 24.180% | 1.0430 | 484.278 | 59.98% |

These are step timings, separate from the [serial end-to-end benchmark](../9abm/README.md).
The rigid 4×1 series spans 115.254–717.214 ms. Its measured wait share
of 77.638% and that slow repeat are retained. The reported medians and
communication aggregates can differ in their sensitivity to outliers.

## Reproduction

For a Git-only replay from the repository root run

```bash
python3 -B rust/reports/9aca/verify.py
python3 -B rust/reports/9cv/exchange.py
```

The first command checks the published subset, archived deltas, matched
file list, affinity records and derived scaling. The second retains the
independent 9cv control. To repeat the raw per-step sums and pairwise
comparisons while the producer directories are retained, submit
[review_parallel_candidate.pbs](../../pbs/review_parallel_candidate.pbs)
at `6ac9aae2a91a12fe9a4d4fd7c4c0a203faf171a4` from the repository root,
with a queue selected from current free resources and backlog.
