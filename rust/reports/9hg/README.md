# Editing rigid rates across deterministic workers

On `a93e77343f0f847f53c796c02ddfa7c66a1caa6e` each of the 60
[histories](segments.tsv) uses serial, four Rayon threads, two MPI
ranks, four MPI ranks with local contacts and the hybrid runner
with either 2 × 2 or 1 × 4 ranks and threads.

| Job | Model | Histories | Segments | Files | Worker files compared |
|---|---|---:|---:|---:|---:|
| 318582 | Rigid turnover in a box and sphere | 24 | 432 | 8,488 | 5,336 |
| 318583 | Pairs inside a compartment | 16 | 288 | 5,184 | 3,264 |
| 318584 | Crossing a compartment wall | 20 | 360 | 6,200 | 3,880 |

Every first edit is applied by Rayon to a checkpoint from MPI. The
second edit runs on four ranks with local contacts. Its checkpoint
uses v45 in eight turnover histories and v46 in eight compartment
histories. All 660 parallel segments match the corresponding serial
file sets. Both uninterrupted and split native continuations match
the final checkpoint digests of [9hd](../9hd/README.md) and
[9hf](../9hf/README.md). The Rust reader also reproduces counts,
observables, trajectories, final coordinates and RNG state after
reading the second serial export. The C++ return verdict in #237
is independent of this worker check. Distributed ownership remains
a separate test.

318585 recomputed all 19,872 files on 4b0c8a1. See the
[replay commands](../../TESTING.md#rigid-rate-changes-across-workers).
