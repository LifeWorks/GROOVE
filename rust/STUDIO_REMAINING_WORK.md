# Studio 0.6.0 delivery register

[Frozen estimates](STUDIO_INDEPENDENCE_PLAN.md) · [Detailed criteria](STUDIO_DEPENDENCY_MATRIX.tsv) · [Recovery](MAINTENANCE_RECOVERY.md)

Verified engineering weight **66/100**. Outstanding **34**. The [44 inherited contracts](IONERDSS_FEATURE_MATRIX.tsv) remain separate.

| Gate | Points | User outcome | Status | Evidence |
|---|---:|---|---|---|
| S01 | 8 | Freeze the dependency graph | verified | 378506 reports/studio06/audit |
| S02 | 10 | Saved trajectory and ordinary movies | verified | 378513 378515 reports/studio06/media |
| S03 | 8 | Independent Simularium adapter | verified | 378514 reports/studio06/media |
| S04 | 6 | Isolated Studio profiles | verified | 378516 reports/studio06/profiles |
| S05 | 12 | Platform wheels | in progress | 378517 Linux, 52575373911 ARM, 52576739393 Windows, Apple queue 52580303681 |
| S06 | 16 | Migration assistant | verified | 378568 reports/studio06/migration |
| S07 | 12 | Independent Qt application and GUI decision | verified | 378570 378571 378572 reports/studio06/desktop and native |
| S08 | 6 | Read-only diagnosis and CLI integration | verified | 378573 378574 reports/studio06/doctor |
| S09 | 6 | Paired deployment and operation measurements | pending | - |
| S10 | 10 | Candidate distribution and integration | pending | - |
| S11 | 6 | Documentation and release review | pending | - |

## Current disposition

S07 and S08 pass. Both prior desktop routes remain. Use the single Rust preview for saved data. Follow macOS capacity in S05 and run the one planned S09 measurement round. Check the guides and packaging before the S10 freeze.

[#678](https://github.com/LifeWorks/GROOVE/issues/678) blocks the package gate.

No scope change for M09, M10 or F01. No publication authorization.
