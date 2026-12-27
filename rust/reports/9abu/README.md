# GitHub reconciliation

## Final state on 27 December 2026 UTC

GitHub returned `CLOSED` and `COMPLETED` for [#101](https://github.com/LifeWorks/GROOVE/issues/101)
at 04:15:13 UTC. The [readback](close-101.json) records both comment
URLs, the branch heads at closure and the repository totals. The existing
[P7–P11 resolution](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)
was reused. Its [stage evidence](../9aca/README.md) and the
[P0 duration correction](../9acd/README.md) are unchanged.

The [final CLI check](final.log.txt) reconciled 572 states. It checked
the labels and comments for all 561 individually reviewed records.
Of 496 closed issues, 495 have verified fixes and one is the distributed
tracker. The 76 open issues have no identified delivery blocker. The
[exceptions](../../ISSUE_RESOLUTION_AUDIT.md#remaining-reviewed-exceptions)
include four partial or interrupted validations and one missing reference.
The other open issues concern 60 upstream defects and 11 reserved records.

The final review compared the source paths for all 65 individually
reviewed open issues at their 29 evidence revisions with `ffca4225`.
No cited original C++ or sample input file differed from its reviewed
version. Changes to the Rust code and the review scripts were considered
against the original requests. For example, the Rust writer handles
[#118](https://github.com/LifeWorks/GROOVE/issues/118) correctly, but
the C++ writer still declares two title lines and writes three. The
collector can now review the missing log in [#403](https://github.com/LifeWorks/GROOVE/issues/403).
The scheduler has yet to explain why 349454 failed to start.

## Reconciliation procedure

The [issue ledger](../../ISSUE_RESOLUTION_AUDIT.tsv) contains the individual findings.
The [readback](remote.tsv) records the issue number, state, class, verified
label, review URL, number of comments, resolution markers and GitHub update
timestamp. Each assessed record was read back with GitHub CLI in batches
of up to 18. The comparison checked the original body, title (including
the recorded translations), prior comments and labels against the initial
snapshot. It also checked the exact text and unique marker of each new
closure against that issue's evidence. The remaining reserved records
are reconciled for inventory and state only.

The ledger separates review notes, a published resolution awaiting the
GitHub state transition and a confirmed closure. A resolution on an open
issue must keep its outstanding gate and work package. The review URL
and single marker prevent a second explanation. A GitHub state readback
is required to count the closure.

The [read-only verifier](../../tools/issue_resolution.py) checks the ledger
against this snapshot. With `--git` it also checks that every cited report
and source path exists at its evidence commit and that the fix commits
are reachable. `--live` reads GitHub, including the review comments, and
requires the same inventory and timestamps. A later edit or newly opened
issue needs reconciliation. The verifier neither posts nor closes anything.

```sh
git fetch origin rust-rewrite
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
gh api rate_limit
python3 -B rust/tools/issue_resolution.py --live
```

Before resuming an interrupted review, compare the exact original question,
the actual code paths, direct evidence and subsequent changes. Check the
current thread for the recorded comment URL and an existing resolution
marker. If an explanation is already present, verify it before proceeding
with any outstanding state change. Preserve historical comments and all
failed attempts.
