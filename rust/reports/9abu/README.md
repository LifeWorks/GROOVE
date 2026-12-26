# GitHub reconciliation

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
