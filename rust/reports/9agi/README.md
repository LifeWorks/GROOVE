# Functional, numerical and parallel results for 2d0def16

The [frozen solver 2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) passed **1,075 default and 63 extended tests**. The seven functional PBS jobs and the [four-program timing](../9agj/README.md) used this exact commit. The installation and timing checks identify the solver by its binary digest. The [last paired run](../9afy/README.md) used the same executable.

## Installation and test inventory

[377050](377050.log.txt) built and installed an exported checkout offline. It exercised the installed simulator and downstream analysis. A continuous run to step 39 and a continuation from step 17 produced identical checkpoints.

The [test inventory](377050.tests.log.txt) includes all [1,067 earlier passes](../9afi/376863.tests.log.txt). Eight additional tests check the simulation stream, cleared visits, six-axis poses, ordered contact export, grouped history recovery, compact search, neighbor ordering and inactive state filtering. [377051](377051.log.txt) ran [all 63 extended cases](377051.results.tsv) against the existing [inventory](../9aea/README.md). This gives 1,138 distinct passes. Optional feature and compatibility checks are counted separately.

## Compatibility and numerical results

[377049](377049.log.txt) passed [13/13 groups](377049.candidate.tsv), [33/33 imports](377049.imports.tsv) and [17/17 exchanges](377049.exchange.tsv). All 367 begin, end, pass, match and equilibrium records match the content in [376862](../9afi/376862.log.txt). The initial line-by-line comparison found two adjacent equilibrium summaries reversed. The [driver](../../tools/upstream_cases/facilitated.py#L87) runs the two programs concurrently. In 376862 C++ finished in 38.107 s and Rust in 54.501 s. In 377049 Rust finished in 37.725 s and C++ in 38.103 s. The checker verifies those two lines by label, including the exact values, and requires the other 365 lines in their original positions. Both original logs remain intact. Use the [dedicated timings](../9agj/README.md) for speed comparisons. The nine intentional rejections retained their names and exit codes. The archive quotes empty detail fields in the exchange table. The checker restores their original spelling and checks the [raw digest](377049.exchange.raw.sha256).

* Serial, Rayon, deterministic MPI and hybrid runs reproduced all 14 files. Native split runs, the gathered two-rank restart, and empty and populated distributed frames passed.
* The sphere retained all 900 points and six conserved totals. Both creation runs recorded 36,234 births. Four reversible fractions met 0.25 ± 0.06 and three catalyst fractions met 1/6 ± 0.04.
* [377054](377054.log.txt) checked 2,712 planar values and 14 annular controls. Key 6 retains the upstream difference of 2.0731e-7 documented in [#631](../9adn/README.md). The independently scaled error is 2.8052e-17 and the [precision record](377054.release_precision.txt) is unchanged.

## Parallel and optional execution

* [377052](377052.log.txt) reproduced all 8,192 [P11 rotation rows](../9fb/metrics.tsv) at each of 1, 2 and 4 ranks. All [17 intervals](377052.intervals.tsv) matched and passed. The [historical failures](../9aeg/README.md) retain their original status.
* [377053](377053.log.txt) passed the Open MPI rsmpi contracts at one and four ranks and compared serial and parallel outputs. The [40 collective records](377053.collectives.tsv) come from [eight separate rank logs](profiles.sha256). Each rank reported 26 all-gathers and zero other collectives. [#637](../9aev/README.md) explains the separate records and includes earlier verification on both Open MPI and MPICH.
* [377056](377056.log.txt) passed all 16 optional CPU search tests. The [PBS assignments](scheduling/allocations.tsv) include one scheduler-selected host on zeke for 377056. The seven CPU jobs ran on capybara, maggard and zeke. The new [compact search comparison](../../src/spatial.rs) also passed in the optional build.

## Recheck

Run `python3 -B rust/reports/9agi/check.py` from the repository root. It verifies the named test inventory, outputs, statistical criteria, rank logs and job receipts. For a new PBS measurement, use the [queue selection instructions](../../TESTING.md#queue-selection) and [recorded requests](queue.tsv). If the job directories have expired, rebuild [376070–376072](../9acl/README.md), [376111](../9acr/README.md) and [376230](../9adm/README.md), verify the digests and substitute their new job IDs. Store new results separately.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
