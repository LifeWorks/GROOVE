# MPI backend decision for 0.4.0

**Selected by the maintainer for 0.4.0 · A with native fallback.** Use `groove-mpi` and `groove-hybrid` (rsmpi) for new MPI work. A fresh Kodiak environment uses Open MPI 5.0.8. An explicitly selected Open MPI 4 remains supported. The direct executables end in `-native`. Existing command names retain their original adapters. The [installation guide](RSMPI_INSTALLATION.md) covers all three stacks. This decision changes the adapter and clean-environment MPI selection only. Provider selection remains independent.

**The measured recommendation was B.** Early adoption is a maintainer choice. The four-host timing uncertainty, libclang build dependency and cost of maintaining two backends remain. The switch does not establish a speed advantage or satisfy every criterion below. Native removal and publication require separate approval.

The [first readback](reports/9agy/README.md) preserves the measured build and the original recommendation. The [command checks](reports/9agz/README.md) and [revised packages](reports/9aha/README.md) cover the new defaults.

## Decision rule and evidence

* **A** requires complete production coverage, accepted deterministic and statistical behavior, cross-backend restart, multi-node and hybrid stability, a competitive sustained solver with representative wall regressions within 5% after considering variability, straightforward deployment and a clear maintenance saving.
* **B** retains both adapters when the portable path is useful and a default switch still has specific deployment, performance or maintenance drawbacks.
* **C** would disfavor migration if a fundamental capability or performance limitation outweighed the benefit of a portable adapter.

The [feature matrix](MPI_BACKEND_FEATURE_MATRIX.md) has no unresolved production gap. [377239, 377241 and 377243](reports/9agw/README.md) verify the affected paths. The [source audit](MPI_BACKEND_AUDIT.md) records the shared Exchange interface and measures the adapter-specific build and runtime code. The [ecosystem review](RSMPI_EVALUATION_REPORT.md) covers the pinned upstream release and future interface limitations. The [same-allocation results](PARALLEL_SCALING_REPORT.md) and [clean installs](reports/9agx/README.md) supply the acceptance evidence.

## Reasons for the original B recommendation

1. **Production behavior is covered.** Both adapters implement the required Exchange operations, support MPI with Rayon, and passed the cross-runtime, four-to-two rank and cross-adapter continuations. Portable adds MPICH. The current differences concern application diagnostics, lifecycle management, tooling, and deployment. Both adapters lack an Exchange primitive for persistent or neighborhood collectives. Neither is needed by the current solver.
2. **Changing adapter offers little speed advantage.** Of [25 matched pairs](reports/9agv/comparisons.tsv), 24 had wall medians within ±5%. The median changes across the pairs were −0.05% wall and +0.05% solver. On long independent motion the wall changes were between −0.92% and +0.48%. At 32 total ranks on four hosts [377257](reports/9agv/377257.runs.tsv) recorded +6.65% wall and +4.12% solver for portable. The ranges overlap and the effect changed sign on one pass. Three repeats do not resolve that uncertainty. Both implementations suffered similar multi-host losses.
3. **Installation works but users take on additional tools.** [377319–377321](reports/9agx/README.md#independent-offline-installations) verified offline deployment and relocation. Building a pair of portable executables added 2.76 s on Open MPI 4 and 3.43 s on 5 in the two same-node observations. The binding requires libclang at build time. All stacks still need a matching compiler wrapper, launcher, runtime and separate installed build. Serial has no MPI requirement.
4. **The near-term maintenance saving is limited.** [Shared counters](MPI_BACKEND_AUDIT.md) centralize the profiling contract. A fallback keeps all ten basic deployment combinations. Full retirement might remove 600–680 lines and four of those cases, after reworking examples, CI, scripts and distributions. That estimate gives no assurance of lower support cost during a transition. The [upstream assessment](RSMPI_EVALUATION_REPORT.md) supports a pinned MPI dependency with local testing.

To meet all the original conditions for option A, we still need a low-friction installation policy, reliable evidence for the four-host case, a clear reduction in maintenance and confirmation that any required new communication operations can be supported. Option C would give up a working MPICH path without evidence of a fundamental limitation. The [migration plan](MPI_BACKEND_MIGRATION_PLAN.md) requires explicit authorization for any change and a native fallback for at least one full release cycle after a switch. Reconsidering removal at 0.6.0 or later requires a separate decision and audit.

## Stack and provider choices

The Open MPI 4.1.8 baseline remains available. Use OB1 with local shared communication and TCP for cross-host portability. [377230](reports/9agv/377230.transports.tsv) verified both adapters on InfiniBand via UCX. On that system, Open MPI 5.0.8 with the matching UCX 1.21 improved the spatial solver versus its TCP baseline. Wall time on Open MPI 4 with its matching UCX 1.20 was within 0.1% of 5. The version comparison alone provides no reason to change defaults. Use [the tuning guide](MPI_TUNING_GUIDE.md) for actual placement and launch examples.
