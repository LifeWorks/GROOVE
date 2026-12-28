# Assembly, numerical and parallel checks on e77683dd

The [frozen revision e77683dd](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682) passed **1,067 default tests and all 63 extended tests**. All seven PBS jobs exited zero. The executable matches [376848](../9afe/376848.log.txt) and the [four-program comparison](../9afj/README.md). The [terminal partner experiment](../9aff/README.md) contributed a test of contact order. Its indexing change is excluded.

## Installation and test inventory

[376863](376863.log.txt) built and installed an exported checkout using offline dependencies, then exercised simulation and downstream analysis. The checkpoint at step 39 matched the checkpoint from step 17 followed by continuation to step 39 byte for byte. The installed binary matches the [candidate](376862.binaries.sha256).

The [test log](376863.tests.log.txt) contains every one of the [preceding 1,058 passes](../9aet/376510.tests.log.txt). Nine additions cover state and occupancy restrictions, two bulk probability comparisons with scalar calculations, three contact order and cutoff cases, spherical reflection, visit reuse and rotational diffusion. [376864](376864.log.txt) ran [all 63 skipped tests](376864.results.tsv). Their names and targets match the [release inventory](../9aea/README.md). This gives 1,130 distinct passes. The optional search tests and compatibility groups below are counted separately.

## Compatibility and numerical results

[376862](376862.log.txt) passed [13/13 groups](376862.candidate.tsv), [33/33 imports](376862.imports.tsv) and [17/17 exchanges](376862.exchange.tsv). All 367 begin, end, pass, match and equilibrium records agree in order and content with [376509](../9aet/376509.log.txt). The nine intentional rejections retained their names and exit codes. The archive quotes empty detail fields in the exchange table. The checker restores their original spelling and checks the [raw digest](376862.exchange.raw.sha256).

* Serial, Rayon, deterministic MPI and hybrid runs reproduced all 14 files. Native split runs, the gathered two-rank restart, and empty and populated distributed frames passed.
* The sphere retained all 900 points and six conserved totals. Both creation runs recorded 36,234 births. Four reversible fractions met 0.25 ± 0.06 and three catalyst fractions met 1/6 ± 0.04.
* [376867](376867.log.txt) checked 2,712 planar values and 14 annular controls. Key 6 retains the upstream difference of 2.0731e-7 documented in [#631](../9adn/README.md). The independently scaled error is 2.8052e-17 and the [precision record](376867.release_precision.txt) is unchanged.

## Parallel and optional execution

* [376865](376865.log.txt) reproduced all 8,192 [P11 rotation rows](../9fb/metrics.tsv) at each of 1, 2 and 4 ranks. All [17 intervals](376865.intervals.tsv) matched and passed. The [historical failures](../9aeg/README.md) retain their original status.
* [376866](376866.log.txt) passed the Open MPI rsmpi contracts at one and four ranks and compared serial and parallel outputs. The [40 collective records](376866.collectives.tsv) come from [eight separate rank logs](profiles.sha256). Each rank reported 26 all-gathers and zero other collectives. [#637](../9aev/README.md) explains the separate records and includes earlier verification on both Open MPI and MPICH.
* [376868](376868.log.txt) passed all 15 optional CPU search tests. The [PBS assignments](scheduling/allocations.tsv) include one scheduler-selected host on zeke for 376867. All seven jobs used CPUs.

## Recheck

Run `python3 -B rust/reports/9afi/check.py` from the repository root. It verifies the named test inventory, outputs, statistical criteria, rank logs and job receipts. For a new PBS measurement, use the [queue selection instructions](../../TESTING.md#queue-selection) and [recorded requests](queue.tsv). If the job directories have expired, rebuild [376070–376072](../9acl/README.md), [376111](../9acr/README.md) and [376230](../9adm/README.md), verify the digests and substitute their new job IDs. Store new results separately.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
