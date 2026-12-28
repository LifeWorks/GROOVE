# GROOVE 0.4.0 parallel performance and MPI backend evaluation

## Outcome on 28 December 2026

**Candidate verified.** The [final receipt](reports/9agy/README.md) ties the [three changes](PERFORMANCE_OPTIMIZATION_REPORT.md) to the [fixed suite](PERFORMANCE_BASELINE.md) and the [same-stack backend assessment](RSMPI_EVALUATION_REPORT.md). There was one implementation attempt per selected change, one set of 85 timed configurations and one integrated regression. The candidate exceeds the large-workload time target. [Weak efficiency and hybrid comparisons](PARALLEL_SCALING_REPORT.md) fell short. [Decision B](MPI_BACKEND_DECISION.md) keeps both adapters and the existing defaults. No further work or publication is scheduled.

## Original constraints

Base [v0.3.1](https://github.com/LifeWorks/GROOVE/tree/v0.3.1), commit `c1ee8ac96ae0a88aa818e14bf66d8ca2bc3b3de7`. Only `feature/parallel-performance` is in development. The release authorization applied to 0.3.1. Keep native MPI as default and rsmpi optional. Both remain supported. Default changes, backend removal, a merge, tag or release require explicit approval. No 0.5 or 0.6 implementation here.

1. Audit actual ownership, movement, ordered decisions, local and replicated work, communication, output, timings, build and installation. Reuse [#98](https://github.com/LifeWorks/GROOVE/issues/98), [9aci](reports/9aci/README.md), [377057](reports/9agj/README.md), [377116](reports/9agn/README.md) and [377122](MPI_BENCHMARK_REPORT.md). Distinguish application phase samples from overlapping MPI counters. Report the audit before selecting changes.
2. Pilot and freeze at most four workload classes. Target 60–300 seconds for the primary long controls. Retain the same inputs, seeds, cadence, numerical operations and restart settings between programs. Compare C++ only where the work is comparable.
3. Use one shared set of measurements for adapters, MPI versions and network transports. Verify the [actual endpoint](reports/9agr/README.md) on assigned hardware. Match ranks, workers and CPU masks. Require one warmup plus three measured repeats per primary configuration. Report medians and spreads. Keep failed samples and exclude only explained invalid launches.
4. Select at most four optimizations from the measured costs. Limit each to two implementation attempts and independent checks. Stop after two consecutive unproductive directions. Retain ordinary solver semantics, existing P0–P11 and 1.4 gates. Share adapter work only with demonstrable maintenance benefit. Allow two attempts per real parity gap. Record other proposals for later.
5. Screen first, then strong scaling at 1–128 cores, weak scaling on one, two and up to four matched hosts, and 1/2/4/8 workers per rank at fixed cores. At most two full performance comparisons, including the rsmpi assessment. Record cost per run, efficiency, bottlenecks and practical limits.
6. Use targeted tests per change and one final integrated regression. Verify restart across rank counts, adapters and MPI implementations, distributed physical and statistical checks, deterministic exact matches and output consumers. Check standalone serial, both Open MPI packages, offline source, portable deployment and checksums.
7. Evaluate the 20% improvement target and the 5% same-implementation backend criterion with measurement variability. Deliver the audit, baseline, scaling data, tuning guidance, backend matrix, migration proposal, decision, release notes and final reports. Stop at the candidate and await the maintainer.

All heavy workloads use PBS on the least busy suitable hosts among zeke, maggard, rose, craven, capybara and kevlishvili. Use separate `target/pbs/<job>` directories and `target/pbs-logs/`. Preserve the original checkout and its independent edits. Deduplicate new faults, track each in English and record pushed fixes and verification before closure.

## Execution record

* [Runtime audit](reports/9agr/README.md), [pilot](reports/9ags/README.md) and [measured bottlenecks](PERFORMANCE_AUDIT.md) informed the [fixed four workloads](PERFORMANCE_BASELINE.md). The short 0.3.1 screen and earlier [#98 campaign](reports/9aci/README.md) remain distinct historical controls.
* Three [individual changes](reports/9agt/README.md) succeeded in one pass each. The [measurement builds](reports/9agu/README.md) use 8b817a1d. No fourth solver project or second full matrix is scheduled.
* [Production parity](MPI_BACKEND_FEATURE_MATRIX.md) and the [integrated checks](reports/9agw/README.md) cover the two adapters on the same solver. The [combined schedule](reports/9agv/queue.tsv) has 85 layouts including the multi-host and worker controls. Each on-disk row is used only once even when it contributes to both scaling and worker analyses.
* [Candidate deployment](reports/9agx/README.md), [backend decision](MPI_BACKEND_DECISION.md), [application guidance](MPI_TUNING_GUIDE.md) and [performance report](PERFORMANCE_OPTIMIZATION_REPORT.md) complete the review. Keep the [future roadmap](MPI_BACKEND_MIGRATION_PLAN.md) separate from this release decision.
