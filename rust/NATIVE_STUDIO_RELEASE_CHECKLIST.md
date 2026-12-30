# Candidate checklist · 0.7.0

[Work register](NATIVE_STUDIO_REMAINING_WORK.md) · [Workflows](NATIVE_STUDIO_WORKFLOW_REPORT.md) · [Supported hosts](NATIVE_STUDIO_PLATFORM_MATRIX.md)

1. Record the source commit and clean worktree on `feature/native-studio`.
   Retain the packaged guide checks before selecting the candidate.
2. Build the same object in isolated PBS directories. Require serial,
   Open MPI 4 and 5, offline parallel sources, native desktop and its
   offline sources, Python source and Linux x86-64 wheel.
3. Verify the same revision on each available non-Kodiak wheel host.
   Record unassigned jobs and every unsuccessful startup. Keep native
   window behavior separate from interpreter tests.
4. Verify program versions, internal digests, toolchain, runtime,
   license material, offline paths and a fresh extraction. Confirm
   actual window interaction, GUI/CLI comparisons, an old project,
   a 0.6.0 continuation and the Python upgrade.
5. Check the established scientific workflows, command guides, Qt,
   Tk, Jupyter, Rayon and both MPI implementations and adapters.
   Preserve failed outputs. Only investigate affected failures.
6. Verify one combined manifest and every staged file. Read back
   `SHA256SUMS` and the revision recorded per artifact. Keep external
   caches out of the distribution.
7. Record the final engineering estimate, technical recommendation,
   outstanding issues and the complete transfer instructions. Leave
   default selection, integration and release to the maintainer.

## Qualification by requirement

All staged files were built from
[9a1c17c726b7d7aeab192ebf62292dd839124ef9](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9).
The [illustrated session](reports/studio07/delivery/desktop/) and
[handoff directory](reports/studio07/handoff/) refer to these same files.

| Acceptance items | Evidence |
|---|---|
| 1–2 · Audit, scope | [Call paths](NATIVE_STUDIO_AUDIT.md), [frozen definitions](NATIVE_STUDIO_DEFINITION_OF_DONE.md), [all 29 operations](NATIVE_STUDIO_FEATURE_MATRIX.tsv) |
| 3–4 · Projects, models | [Edit, check, locate, preserve and reopen](NATIVE_MODEL_EDITOR_REPORT.md) |
| 5–6 · Run, stop, seed, replay, restart | [Run manager](NATIVE_SIMULATION_MANAGER_REPORT.md), [receipts](reports/studio07/delivery/desktop/receipts/), [same-version checks](reports/studio07/delivery/desktop/checkpoints.sha256), [upgrade](reports/studio07/delivery/desktop/upgrade.sha256) |
| 7–9 · Results, figures, export | [Analysis](NATIVE_ANALYSIS_REPORT.md), [figure checks](NATIVE_PLOTTING_REPORT.md), [actual exports](reports/studio07/delivery/desktop/joined/) |
| 10–12 · Independence, interactions, images | [Isolation method](NATIVE_STUDIO_DEPENDENCY_REPORT.md), [A–H](NATIVE_STUDIO_WORKFLOW_REPORT.md), [20 installed captures](reports/studio07/delivery/desktop/screens/) |
| 13–15 · Consistency and earlier workflows | [Scientific comparisons](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md), [44 contracts](reports/studio07/delivery/contracts.tsv), [parallel, solver and default checks](NATIVE_STUDIO_REGRESSION_REPORT.md) |
| 16–17 · Cost and recommendation | [Paired study](NATIVE_STUDIO_PERFORMANCE_REPORT.md), [deployment](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md), [decision B](GUI_DEFAULT_DECISION.md) |
| 18 · Documentation | [User index](../docs/README.md), [tutorial](../docs/studio-tutorial.md), [tested commands](reports/studio07/delivery/guides/) |
| 19–20 · Installs and joint regression | [Local builds](reports/studio07/delivery/), [hosted records](reports/studio07/platforms/), [joint cases](reports/studio07/delivery/cases.tsv), [checksums](reports/studio07/handoff/SHA256SUMS) checked in [378876](reports/studio07/jobs/378876.log.txt) |
| 21 and 23 · Issues | [Remediation and exclusions](reports/studio07/issues/). All 21 branch fixes have a verification record and closure. No outstanding delivery issue. |
| 22 and 24 · Source and report | [Branch and exact report checkpoint](MAINTENANCE_RECOVERY.md), [evidence index](reports/studio07/), [acceptance report](NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) |

The maintainer approved the merge and [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0)
after reviewing this candidate. Command defaults are unchanged. The
native desktop requires the documented Linux x86-64 graphics libraries.
No package registry submission is included.
