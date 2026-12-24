# Distributed rigid assemblies on MPI

The [queue](queue.tsv), [placement decisions](scheduling/decisions.tsv)
and [receipts](receipts.tsv) distinguish the solver and validation driver.
All three jobs used four CPU slots on one node. The
[driver](../../pbs/domain_assemblies.py) builds MPI and hybrid programs
and uses the data merger on the same revision as the solver.

| Job | Solver | Driver | Completed comparisons | Outcome |
| --- | --- | --- | --- | --- |
| 333967 | a17acae | 404761c | [11](original.tsv) | [#268](https://github.com/LifeWorks/GROOVE/issues/268) at the four-rank hexamer CIF |
| 334139 | a17acae | f9a78e0 | [20](ordered.tsv) | [#269](https://github.com/LifeWorks/GROOVE/issues/269) at the first hetTrimer run |
| 334787 | a08cb30 | 8238f12 | [35](assemblies.tsv) | All comparisons completed |

The first driver expected identical frame order across partitions.
The correction verifies the CIF header and consecutive atom numbers,
then orders entities by stable ID and preserves the site sequence
within each entity. All earlier non-CIF digests are retained.
The [second diagnostic](334139.shared.log.txt) concerns the original
templates with transition tables enabled for A, B and C. The final run
keeps all three active. See [9ih](../9ih/README.md) for the corresponding
single-region serial comparison and a separate remote monomer.

The trimer, mobile trimer, hexamer, seven-site clathrin, competing
partners, stateful competing partners and spherical case each run on
one MPI rank, four rebalanced MPI ranks and two hybrid ranks with two
threads each. Use the hybrid checkpoint midway for both a four-rank
and a single-rank continuation. Pose rows include site rotations and
both directions of every bond. The driver checks the time series,
event trace, final CIF and scheduled complex JSON against uninterrupted
runs. Compare lifetime bins and transition cells at common sample
times, including continuity at the extra cut. The two continuation
branches must give identical merged observables and histograms.

Counting only the uninterrupted four-rank runs gives 28 associations,
25 across partitions, 27 releases and 83 component migrations, 43 of
them linked. These small fixtures had one region per step and no
mandatory replay. They exercise migration and competing rules without
establishing independent-region scalability or dense overlap behavior.
Run `python3 -B rust/reports/9ii/check.py` at the repository root for
the archived digest and event checks. See the
[PBS commands](../../TESTING.md#distributed-rigid-contact-regions) to
recreate the full data.
