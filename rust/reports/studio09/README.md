# Modeling independence evidence

[Scope](../../MODELING_INDEPENDENCE_PLAN.md) · [Jobs and pinned revisions](jobs/index.tsv) · [User guide](../../../docs/studio-model-projects.md)

The receipt for each job is called `jobs/NUMBER.receipt.txt`. The adjacent
logs replace local path prefixes. Full traces and output files, including
failures, remain in `target/pbs/NUMBER.bcm11` in the studio09 checkout.
The initial jobs used development binaries before the package version bump.

| What was checked | Evidence |
|---|---|
| Original desktop and solver | [379444](jobs/379444.log.txt) |
| Rust model, portable CLI, edit and export | [Formatting stop](jobs/379455.log.txt), [379456](jobs/379456.log.txt), [20 matching files](jobs/379456.output.sha256.txt), [mapped templates](jobs/379474.log.txt) |
| Standalone records and original classes | [379470](jobs/379470.log.txt), [379475](jobs/379475.log.txt), [379503 on 0.9.0](jobs/379503.log.txt) |
| Native template and camera | [Original build error](jobs/379480.log.txt), [379486 and both recorded views](editor/) |
| Draft, review, restore, run, results and 3D | [Original build error](jobs/379487.log.txt), [379488](jobs/379488.log.txt), [window captures](snapshot/) and [23 raw file hashes](jobs/379488.snapshot.sha256.txt) |
| Installed route and updated dialogs | [379489](jobs/379489.log.txt), [save](launch/save-snapshot.png), [restore](launch/restore-snapshot.png), [379514](jobs/379514.log.txt) |
| Actual template frame and missing file diagnostic | [379502](jobs/379502.log.txt) |
| Reviewed solver diff, historical archives | [Failed interpreter](jobs/379504.log.txt), [379505](jobs/379505.log.txt) |
| Package guide and notices | [Missing notice](jobs/379511.log.txt), [379513](jobs/379513.log.txt), [target lists](preflight/) |
| Identical installed examples | [CLI](preflight/portable.json), [Python](preflight/python.json) and [edited model](preflight/longer.json) |
| Stub validation, original and fixed checks on one wheel | [379515](jobs/379515.log.txt) |

## Installed candidate

[Acceptance status](../../MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md) · [Model transfer and real desktop windows](delivery/) · [Original candidate source](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab)

| Component | Readback |
|---|---|
| Linux x86-64 desktop and offline source | [379516](jobs/379516.log.txt), [restored model](delivery/model.groove.json), [23 digests](delivery/snapshot.sha256) |
| Serial, Open MPI 4, Open MPI 5, offline parallel build | [379522](jobs/379522.log.txt), [379518](jobs/379518.log.txt), [379517](jobs/379517.log.txt), [379520](jobs/379520.log.txt) |
| Python wheel and source | [379519](jobs/379519.log.txt) stopped on n098 without the system 3.11 executable. Only the [379528](jobs/379528.log.txt) build on n051 passed all [five environments](platforms/linux-x86_64/). The two archives are kept separate. |
| Frozen default suite and issue reconciliation | [379521](jobs/379521.log.txt) and [379523](jobs/379523.log.txt) |
| Collected files, installed integration and studies | [379535](jobs/379535.log.txt), [379536](jobs/379536.log.txt), [379537](jobs/379537.log.txt), [ten native exports](delivery/crosscheck.log.txt) |

[PBS 379542](jobs/379542.log.txt) reconciled the six new tests, the
[44 inherited contracts](delivery/contracts.tsv), all 26 retained
[installed captures](delivery/captures.tsv) and the model transfer.
[Hosted records](platforms/) cover three additional wheel targets
and the unassigned Apple Silicon job. [379816](jobs/379816.log.txt)
staged [11 primary files](delivery/inventory.tsv) and
[two separate previews](delivery/previews.tsv). See the [six work items](tasks.tsv).

[Issue evidence](../../ISSUE_RESOLUTION_AUDIT.md) includes the original failures.
Local checks of Cargo metadata for other architectures do not prove that a
desktop starts on those machines. Read platform and installation evidence
separately.
