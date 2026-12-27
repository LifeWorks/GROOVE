# Portable MPI evaluation for [#98](https://github.com/LifeWorks/GROOVE/issues/98)

**Keep rsmpi optional.** It expands deployment to MPICH.
The established Open MPI 4 transport remains the default. With the same
Open MPI installation, the wall-time changes across the tested layouts
ranged from 2.54% faster to 3.47% slower. There is no consistent speed
advantage. No reaction, domain ownership or checkpoint policy changed.

## Build and compatibility

Use the [offline instructions](../../rsmpi/README.md) and [build records](build.md).
The tested code is [5cd82848](https://github.com/LifeWorks/GROOVE/commit/5cd8284882ccfee85743b65aab1696c3f76d11c6).
Both new binaries implement [the original exchange interface](../../src/distributed.rs)
and preserve 8-byte length headers, rank order, zero-count exchanges and
the optional profiling counters. The standalone workspace uses generated
bindings and avoids tying its code to the Open MPI 4 handle representation.
Its cost is a separate lock file, dependency preparation, libclang and
one build per target MPI. The simpler existing path keeps working.

| Implementation | Existing runner | rsmpi | Hybrid | Offline build | Evidence |
|---|---|---|---|---|---|
| Open MPI 4.1.8 | Passed | Passed | Passed | Passed | [375894](375894.log.txt) |
| MPICH 4.1.1, TCP provider | Specific to Open MPI 4 | Passed | Passed | Passed | [375895](375895.log.txt) |
| Open MPI 5 | Outside current build | Unverified | Unverified | Unavailable | No local installation found |
| Intel MPI | Outside current build | Unverified | Unverified | Unavailable | No local installation found |

[375891](375891.log.txt) and [375892](375892.log.txt) retain the first
failures. See [the two corrections and smoke comparison](build.md).

## Matched runs

PBS [375902](375902.log.txt) used n049. [375905](375905.log.txt) used n048
and n049 with 32 slots per host, over eth0. Both used EPYC 7662 nodes.
Run the [archived checks](check.py) with `python3 -B rust/reports/9aci/check.py`.
They reconcile seven receipts, 13 rigid smoke files, 159 MPI launches,
86 output digests and 45 timing summaries.

- The [original three-rule fixture](../../tests/fixtures/pair/distributed_many.inp),
  seed 1, emitted 31 proposals, 20 cross-partition joins, 23 releases
  and five dimer migrations by step 32. The [independent check](../../pbs/domain_rules.py)
  verified the competing proposals, coordinates, reciprocal bonds, owner
  changes and checkpoints against [the original record](../9dj/rules.tsv).
  Each backend read another backend's four-rank checkpoint at step 8,
  continued on two ranks with two threads each and matched every remaining
  physical frame. The 16 proposals, 12 cross-partition joins, 16 releases
  and four migrations after restart agreed on both allocations.
- Resident motion for 108 particles used seed 123. Four ranks ran to step
  19 and two hybrid ranks resumed from another backend's native file through
  step 39. Every output matched the corresponding serial segment. The
  final native checkpoint also matched the continuous serial run.
- Deterministic local contacts used the original 2,000-particle reversible
  input, seed 123, default output cadence and 64 advances. All 135 launches
  matched the serial output directory. The remaining 24 launches covered
  domain and resident execution. Only duration columns in traffic and
  exchange TSVs were removed for the equality comparisons. The original
  counters, checkpoint files, events and message counts were retained.
  The distributed stream uses its own reference, separate from serial.

| Nodes | Ranks × threads | Existing Open MPI s | rsmpi Open MPI s | rsmpi MPICH s |
|---|---|---:|---:|---:|
| 1 | 4 × 1 | 0.574 | 0.593 | 0.848 |
| 1 | 4 × 2 | 0.597 | 0.603 | 0.899 |
| 1 | 64 × 1 | 1.750 | 1.730 | 2.053 |
| 2 | 4 × 1 | 1.178 | 1.156 | 1.485 |
| 2 | 4 × 2 | 1.174 | 1.162 | 1.530 |
| 2 | 64 × 1 | 1.860 | 1.853 | 2.742 |

Wall medians include launcher, rank setup, simulation and output. Order
rotated over three repetitions per backend and layout. One host used 1,
2, 4, 8, 16, 32 and 64 ranks. Two hosts started at 2. Both included the
4 × 2 hybrid control. The second metric sums each rank's collective times
and takes the slowest rank, then the median across repetitions. At 64
ranks the one-host values were 0.211, 0.212 and 0.169 s. Two hosts took
0.296, 0.299 and 0.896 s respectively. This includes MPI progress and
waiting. Launch cost is important for this short input. The MPICH result
includes its launcher and provider choice. It cannot isolate a binding
overhead. These measurements do not support scaling this small job to
64 ranks for speed.

| Evidence | One node | Two nodes |
|---|---|---|
| Hardware and allocation | [hardware](375902.hardware.txt), [slots](375902.allocation.txt) | [hardware](375905.hardware.txt), [slots](375905.allocation.txt) |
| Placement | [CPU assignments](375902.placement.tsv) | [CPU assignments](375905.placement.tsv), [host audit](375905.host_check.tsv) |
| Output and checkpoints | [hashes](375902.files.tsv), [events](375902.events.tsv) | [hashes](375905.files.tsv), [events](375905.events.tsv) |
| Measurements | [runs](375902.runs.tsv), [medians](375902.summary.tsv) | [runs](375905.runs.tsv), [medians](375905.summary.tsv) |
| Communication | [collectives](375902.calls.tsv), [exchange](375902.exchange.tsv) | [collectives](375905.calls.tsv), [exchange](375905.exchange.tsv) |

## Placement correction and accounting

[375904](375904.log.txt) was rejected because its [environment labels](375904.placement.txt)
showed repeated cores on the same host. [#580](https://github.com/LifeWorks/GROOVE/issues/580)
was fixed in [0e3a4657](https://github.com/LifeWorks/GROOVE/commit/0e3a4657b06bcbadf5d8789b35ce8f8a3ab5452a).
Each rank reads the physical host name and the driver verifies the exact
allocation, placement equality and disjoint CPUs. Of 1,206 recorded rank
starts in 375905, 603 inherited a different host name. Both physical
hosts were used. The [PBS receipts](receipts.tsv) report zero elapsed
time for both two-node jobs despite distinct start and end times. All
performance figures use monotonic clocks in the driver or the ranks.

For reproduction, run the two [build jobs](build.md) first, substitute
their full PBS job IDs in [the recorded variables](queue.tsv) and submit
[one](../../pbs/rsmpi_eval.pbs) and [two](../../pbs/rsmpi_multinode.pbs)
node jobs. The updated [driver](../../pbs/rsmpi_compare.py) supports both.
Select the queue [by current availability](../../TESTING.md#queue-selection)
and keep the five-queue [decision log](scheduling/decisions.tsv).

```bash
rev=5cd8284882ccfee85743b65aab1696c3f76d11c6
driver=0e3a4657b06bcbadf5d8789b35ce8f8a3ab5452a
vars="REVISION=$rev,DRIVER=$driver,OMPI_BUILD=$OMPI_BUILD,MPICH_BUILD=$MPICH_BUILD"
qsub -q "$ONE_QUEUE" -o target/pbs-logs/ -v "$vars" rust/pbs/rsmpi_eval.pbs
qsub -q "$TWO_QUEUE" -o target/pbs-logs/ -v "$vars" rust/pbs/rsmpi_multinode.pbs
```
