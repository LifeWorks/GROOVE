# Keep closure evidence separate from later runs

At [e0fcf7ba](https://github.com/LifeWorks/GROOVE/commit/e0fcf7ba01a767a72e2796e0a63548f4f6ac3080)
the upstream inventory passed, but the issue audit exited 1 on
`AssertionError: 582`. The handoff had appended later jobs to a feature
whose GitHub resolution was already pinned. [#636](https://github.com/LifeWorks/GROOVE/issues/636)
records this inconsistency.

The register's `rust_revision`, `rust_paths`, `evidence` and `pbs` fields now
cite the relevant original closure for each of the 31 verified groups.
The decision text and the links below retain separate context. The
ledger and historical measurements were unchanged by this repair.

| Issue | Original evidence | Related work preserved separately |
|---|---|---|
| #582 | [376138 exchange](../9acu/README.md) and [376140 imports](../9act/README.md) | [376263 and 376264](../9adv/README.md) after #633 and #634. [376267](../9adw/README.md) confirmed [33 imports](../9adw/376267.imports.tsv) and [17 exchanges](../9adw/376267.exchange.tsv). |
| #604 | [0f287443](https://github.com/LifeWorks/GROOVE/commit/0f28744330b5f10b560e955f16edc4e13777bd2d) and [376159](../9acw/README.md) | Follow-up placement work at `ed376763` covers both #604 and #605. |
| #627 | [376220](../9adk/README.md) and the fix in `src/assembly/cluster.rs` | The related assembly, complex and topology paths are still identified in the decision. |
| #629 | [376237](../9adn/README.md) | [376230](../9adm/README.md) generated the reference. [376269](../9adw/376269.log.txt) checked the candidate. |
| #630 | [376238](../9ado/README.md) | [376269](../9adw/README.md) repeated the area checks and preserved the independently assessed #631 difference. |

Both modes of the [upstream checker](../../tools/upstream.py) reuse the
[issue audit](../../tools/issue_resolution.py) evidence checks for published
rows. The [test](../../tools/test_issue_resolution.py) distinguishes a later
successful receipt from one present at closure. The new check also rejected
the affected register on #582 before its correction.

## Verification

[Offline check output](register-020.txt) covers 12 tests, the 31 closures,
the 634 records already in the ledger before closing #636, and the
previously accepted results. The PBS job IDs above identify the records
read by these checks. No simulation needed to be repeated. From the repository
root with the upstream history fetched, run

```bash
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/upstream.py --check
python3 -B rust/tools/upstream.py --check-git
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
python3 -B rust/tools/feature_matrix.py --check
python3 -B rust/reports/9adw/check.py
python3 -B rust/reports/9adx/check.py
python3 -B rust/reports/9adz/check.py
```

On the staging host use [the archive check](../9adx/README.md#check-or-recover)
as well. The [current audit](../../ISSUE_RESOLUTION_AUDIT.md) includes
subsequent reviews and the latest remote reconciliation.
