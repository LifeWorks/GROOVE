# Studio 0.6.0 delivery register

[Frozen estimates](STUDIO_INDEPENDENCE_PLAN.md) · [Detailed criteria](STUDIO_DEPENDENCY_MATRIX.tsv) · [Recovery](MAINTENANCE_RECOVERY.md)

Verified engineering weight **100/100**. Outstanding **0**. The [44 inherited contracts](IONERDSS_FEATURE_MATRIX.tsv) remain separate.

| Gate | Points | User outcome | Status | Evidence |
|---|---:|---|---|---|
| S01 | 8 | Freeze the dependency graph | verified | 378506 reports/studio06/audit |
| S02 | 10 | Saved trajectory and ordinary movies | verified | 378513 378515 reports/studio06/media |
| S03 | 8 | Independent Simularium adapter | verified | 378514 reports/studio06/media |
| S04 | 6 | Isolated Studio profiles | verified | 378516 reports/studio06/profiles |
| S05 | 12 | Platform wheels | verified | [Four verified platforms](PLATFORM_SUPPORT_MATRIX.md) via PBS 378597 and Actions 52588745551. Apple Silicon C, no assigned host. |
| S06 | 16 | Migration assistant | verified | 378568 reports/studio06/migration |
| S07 | 12 | Independent Qt application and GUI decision | verified | 378570 378571 378572 reports/studio06/desktop and native |
| S08 | 6 | Read-only diagnosis and CLI integration | verified | 378573 378574 reports/studio06/doctor |
| S09 | 6 | Paired deployment and operation measurements | verified | 378581 failure, 378582 112 observations in reports/studio06/performance |
| S10 | 10 | Candidate distribution and integration | verified | [Installed tests](reports/studio06/delivery/), [native checks](reports/studio06/platform-final/), [PBS 378663](reports/studio06/handoff/) 11 verified files at 7297914a. |
| S11 | 6 | Documentation and release review | verified | [Acceptance report](STUDIO_FINAL_ACCEPTANCE_REPORT.md) fac22877, [installed examples](reports/studio06/delivery/), [live reconciliation](reports/studio06/issue-check/closed.txt) and [inventory](reports/studio06/handoff/). |

## Current disposition

All 11 weighted gates are complete. [Product and verification records](STUDIO_FINAL_ACCEPTANCE_REPORT.md) close this scope. [Apple Silicon](PLATFORM_SUPPORT_MATRIX.md) remains unverified because the hosted service never assigned a runner. No Apple Silicon file is offered. The verified set has four wheel targets. The maintainer approved these files for [v0.6.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0).

[Eight Studio issues](reports/studio06/issue-check/studio-issues.tsv) are closed and [zero open delivery gates](reports/studio06/issue-check/closed.txt) remain. The 21 other issues retain their existing dispositions.

No scope change for M09, M10 or F01. The release covers GitHub and excludes registry uploads.
