# Verification of the catalyst and contact-order changes

The [development solver dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085) passed **1,058 default and 63 extended tests**. All seven PBS requests on this revision returned zero. An additional check found incomplete MPI timing lines in 376513. [Issue #637 and two targeted reruns](../9aev/README.md) account for that gap. The solver stayed unchanged. [376516](../9aeu/README.md) measures the same development executable.

## Installation and test inventory

[376510](376510.log.txt) installed from an exported checkout with offline dependencies, ran a simulation and checked downstream analysis. The native checkpoint after 39 steps was byte-identical to the checkpoint after 17 steps and continuation through step 39. The installed binary matches the [candidate](376509.binaries.sha256).

The [default test log](376510.tests.log.txt) contains every one of the [preceding 1,054 passes](../9aek/376462.tests.log.txt) with four additions. They cover diagonal distances at the search cutoff, continuing catalyst encounters with separate and paired evaluation, single-particle drag after changes of template, and agreement of dense and sparse contact ordering including duplicates. An existing cluster test now also checks the sweep after an encounter has been evaluated. [376511](376511.log.txt) passed [all 63 cases](376511.results.tsv) skipped by the default command. Their names and targets match the [release inventory](../9aea/README.md). This gives 1,121 distinct passes. The other checks below are counted separately.

## Compatibility and physical results

[376509](376509.log.txt) passed [13/13 groups](376509.candidate.tsv), [33/33 imports](376509.imports.tsv) and [17/17 exchanges](376509.exchange.tsv). All 367 begin, end, pass, match and equilibrium records agree in order and content with [376461](../9aek/376461.log.txt). The nine expected negative cases retain their original names and exit codes. The archive quotes empty detail fields in the exchange table. The checker restores the original spelling and checks its [digest](376509.exchange.raw.sha256).

* Serial, Rayon, deterministic MPI and hybrid runs produced the same 14 files. Native split runs, the gathered two-rank restart, and empty and populated distributed snapshots passed.
* The sphere retained all 900 points and six conserved totals. Both creation runs recorded 36,234 births. Four reversible fractions met 0.25 ± 0.06 and three catalyst fractions met 1/6 ± 0.04.
* [376514](376514.log.txt) covered 2,712 planar values and 14 annular controls. Key 6 retains the [#631 difference](../9adn/README.md) of 2.0731e-7 from the upstream result. The independently scaled error is 2.8052e-17 and the [precision record](376514.release_precision.txt) is unchanged.

## Parallel and optional execution

* [376512](376512.log.txt) reproduced the original [P11 rotation data](../9fb/metrics.tsv), all 8,192 rows at each of 1, 2 and 4 ranks. All [17 statistical intervals](376512.intervals.tsv) matched and passed. The [historical failures](../9aeg/README.md) retain their original status.
* [376513](376513.log.txt) passed the one- and four-rank rsmpi contracts and serial file comparisons. Its merged console contains only five complete all-gather lines out of eight. Use [376517 and 376518](../9aev/README.md) for the verified per-rank totals on Open MPI and MPICH.
* [376515](376515.log.txt) passed 12 tests with the optional CPU search interface. These results cover CPU execution only.

## Recheck

Run `python3 -B rust/reports/9aet/check.py` from the repository root. It requires both replacement MPI runs. For a new PBS measurement, use the [queue selection instructions](../../TESTING.md#queue-selection), [requests](queue.tsv) and the [corrected rsmpi driver](../9aev/queue.tsv). If previous job directories have expired, rebuild [376070–376072](../9acl/README.md), [376111](../9acr/README.md) and [376230](../9adm/README.md), verify their digests and substitute their new job IDs. Store new results separately.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
