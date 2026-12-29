# Studio 0.6.0 delivery register

[Frozen estimates](STUDIO_INDEPENDENCE_PLAN.md) · [Detailed criteria](STUDIO_DEPENDENCY_MATRIX.tsv) · [Recovery](MAINTENANCE_RECOVERY.md)

Verified engineering weight **84/100**. Outstanding **16**. The [44 inherited contracts](IONERDSS_FEATURE_MATRIX.tsv) remain separate.

| Gate | Points | User outcome | Status | Evidence |
|---|---:|---|---|---|
| S01 | 8 | Freeze the dependency graph | verified | 378506 reports/studio06/audit |
| S02 | 10 | Saved trajectory and ordinary movies | verified | 378513 378515 reports/studio06/media |
| S03 | 8 | Independent Simularium adapter | verified | 378514 reports/studio06/media |
| S04 | 6 | Isolated Studio profiles | verified | 378516 reports/studio06/profiles |
| S05 | 12 | Platform wheels | verified | PBS 378517, 378586. Actions 52575373911, 52576739393 and 52584111296. Apple Silicon unavailable in 52575373911 and 52580303681. |
| S06 | 16 | Migration assistant | verified | 378568 reports/studio06/migration |
| S07 | 12 | Independent Qt application and GUI decision | verified | 378570 378571 378572 reports/studio06/desktop and native |
| S08 | 6 | Read-only diagnosis and CLI integration | verified | 378573 378574 reports/studio06/doctor |
| S09 | 6 | Paired deployment and operation measurements | verified | 378581 failure, 378582 112 observations in reports/studio06/performance |
| S10 | 10 | Candidate distribution and integration | in progress | 378584 reproduced #678. Offline viewer 378585, wheel 378586, upgrade 378587 rehearsed. Frozen artifacts pending. |
| S11 | 6 | Documentation and release review | in progress | 378584 23 guides and 240 local links in the preflight layout |

## Current disposition

S05 evaluated all five hosts. Four native pilot builds passed. Apple Silicon has two unassigned jobs. Admit only verified same-revision wheels to S10. S11 retains the issue review, documentation evidence and handoff.

[#678](https://github.com/LifeWorks/GROOVE/issues/678) blocks the package gate.

No scope change for M09, M10 or F01. No publication authorization.
