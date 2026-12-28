# Conditional MPI roadmap

The [architecture audit](MPI_BACKEND_AUDIT.md) identifies a shared production solver and separate MPI adapters. The [feature matrix](MPI_BACKEND_FEATURE_MATRIX.md), [deployment record](RSMPI_INSTALLATION.md) and [decision](MPI_BACKEND_DECISION.md) control any future change. Keep Open MPI version, adapter and transport choices independent.

| Release | Scope and exit gate |
|---|---|
| 0.3.0 | Rust reproduction and CPU work, [released](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0). |
| 0.3.1 | Direct Open MPI 4 and 5, optional rsmpi, [released](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1). |
| 0.4.0 | Share useful instrumentation, perform a single comparison and verify offline deployment. Apply the authorized rsmpi and Open MPI 5 defaults, ship both adapters and keep compatibility commands. [Released as v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0). |
| 0.5.0 decision point | Review practical experience with the portable default. Preserve native executables, CLI names or documented aliases, fallback packages, lockfiles, launcher checks and test coverage throughout at least one full released cycle. |
| 0.6.0 or later decision point | Only after practical adoption, repeat an independent capability, deployment and performance audit. Require a migration guide and explicit approval before any native removal. Preserve all tags, archives and historic reproduction instructions. |

The [maintainer chose A](MPI_BACKEND_DECISION.md) after the measurements supported B. Keep the following criteria for evaluating deployment experience. No later release work is underway.

## Evidence needed to change the recommendation

* Require all production A/B gates including abnormal exit and cross-adapter restart. Compare wall and solver time on the same implementation, provider, CPU mask and workload. Require representative regressions within 5%, accounting for sample variability, and no substantial isolated model loss. Keep evidence of slower layouts.
* Require repeatable multi-host operation, a usable offline source archive, independent installation prefixes, a runtime-specific binary policy and acceptable toolchain requirements. Keep the serial workspace free of MPI requirements.
* Inventory the direct entrypoints and [26 PBS references](reports/9agw/count.tsv) against then-current code. Retain selection and mismatch checks, preserve the direct mapping for `nerdss-rs-mpi` and `nerdss-rs-hybrid`, and move the remaining live-peer, replay, sparse and P11 harnesses behind shared test entrypoints before retirement. Update CI, examples, recipes, packaging, runtime dependencies and support documentation in the same transition.
* Prove the binding can express the next required communication primitive before dropping a fallback. Both current adapters complete each exchange synchronously. A design requiring persistent or graph collectives needs a separate assessment. Avoid speculative interfaces and preserve the existing solver boundary.

A conditional roadmap conveys no release, merge, removal or default-switch authorization. Only the 0.4.0 work is in scope here.
