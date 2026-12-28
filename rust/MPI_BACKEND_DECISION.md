# MPI backend decision for 0.4.0

The default adapter remains the direct Open MPI implementation. The independent decisions are which Rust adapter to maintain, which MPI library to load and which network provider to use. No setting changes as a side effect of this assessment.

## Decision rule and evidence

* **A** requires complete production coverage, accepted deterministic and statistical behavior, cross-backend restart, multi-node and hybrid stability, a competitive sustained solver with representative wall regressions within 5% after considering variability, straightforward deployment and a clear maintenance saving.
* **B** retains both adapters when the portable path is useful and a default switch still has specific deployment, performance or maintenance drawbacks.
* **C** would disfavor migration if a fundamental capability or performance limitation outweighed the benefit of a portable adapter.

The [feature matrix](MPI_BACKEND_FEATURE_MATRIX.md) has no unresolved production gap. [377239, 377241 and 377243](reports/9agw/README.md) verify the affected paths. The [source audit](MPI_BACKEND_AUDIT.md) records the shared Exchange interface and measures the adapter-specific build and runtime code. The [ecosystem review](RSMPI_EVALUATION_REPORT.md) covers the pinned upstream release and future interface limitations. The [same-allocation results](PARALLEL_SCALING_REPORT.md) and [clean installs](reports/9agx/README.md) supply the acceptance evidence.

The decision for a possible 0.5.0 switch remains pending the full fixed measurements and installation checks. The [migration plan](MPI_BACKEND_MIGRATION_PLAN.md) keeps a fallback for a complete release cycle under a separately approved switch. Reconsidering removal at 0.6.0 or later requires another explicit decision and an independent audit.
