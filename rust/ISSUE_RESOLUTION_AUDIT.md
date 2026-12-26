# GitHub issue resolution audit

**In progress** on `rust-rewrite`. The opening snapshot contained **458 open issues** on 26 December 2026 UTC. The [issue ledger](ISSUE_RESOLUTION_AUDIT.tsv) retains one row per original issue and identifies later additions. It currently contains 501 rows. This audit has closed **132** with individual explanations and verified the resulting state on GitHub. The recorded open count is **369**. Reconcile external activity before final delivery.

| Class | Basis | Total | Reviewed | Closed here | Open |
|---|---|---:|---:|---:|---:|
| A | Fixed and verified | 63 | 63 | 63 | 0 |
| B | Fixed, pending verification | 0 | 0 | 0 | 0 |
| C | Unresolved Rust bug | 3 | 3 | 0 | 3 |
| D | Confirmed C++ upstream bug | 30 | 30 | 0 | 30 |
| E | Test infrastructure or validation | 71 | 71 | 69 | 2 |
| F | Enhancement or scheduled work | 3 | 1 | 0 | 3 |
| G | Duplicate or superseded | 0 | 0 | 0 | 0 |
| H | Insufficient evidence | 331 | 0 | 0 | 331 |

- 168 individual determinations, 327 awaiting source review, 6 reserved under existing scope decisions. Only the reviewed column represents completed evidence review. H includes unreviewed records provisionally until a decision is supported. No pending row is grounds for closure.
- 63 verified and fixed implementation issues and 69 verified infrastructure fixes. 168 issues have a confirmed audit label. E retains its own category after closing. Confirmed C++ defects stay open while the C++ problem remains.
- 4 open issues are currently confirmed delivery gates. Impact remains undetermined for 327. These are not final totals. Review the [remaining work](REMAINING_WORK.md), [feature dispositions](FEATURE_PARITY_AUDIT.md) and [release criteria](DEFINITION_OF_DONE.md) together. An issue class and a feature class answer different questions.
- #101 is required development under F and stays open through all five checks. #98 and #102 remain reserved for after delivery. A closed Rust issue does not mean that a change has been released or merged into the default branch.

## Open delivery gates with reviewed evidence

| Issue | Work | Class | Outstanding acceptance condition |
|---|---|---|---|
| [#101](https://github.com/LifeWorks/GROOVE/issues/101) | W15 | F | Keep open through W13, W15 and W16. Record all five stage results on the same code including live ownership, restarts, performance, statistics and the exact deterministic paths. |
| [#500](https://github.com/LifeWorks/GROOVE/issues/500) | W06 | C | Support the original one-way input with no reverse draw. Match the original contact, ordered trajectory, generator and both native and serial returns. |
| [#501](https://github.com/LifeWorks/GROOVE/issues/501) | W06 | C | Accept the explicit state, preserve the inactive alternative and match the original four count columns, poses and generator, including after reload. |
| [#502](https://github.com/LifeWorks/GROOVE/issues/502) | W06 | C | Use the actual interface and retain its offset in binding, motion, separation, output and continuation. Preserve the #80 conflict criterion. |

## Evidence and recovery

1. The initial `gh issue list --repo LifeWorks/GROOVE --state all --limit 600 --json number,title,url,state,updatedAt` returned 458 open records. GitHub CLI GraphQL reads added labels, issue text, comments and linked timeline events in small groups. The six reserved records were kept at metadata level. The initial in-scope snapshot contains 75 comments across 64 issues and 1,169 timeline events, including 824 commit references. #101 and #222 required extra pages. The ledger retains counts and the referenced commit IDs separately from reviewed fix IDs.
2. The local read cache is `target/issue-audit/20261226/`. The immutable issue number, title, URL and initial timestamp in the TSV allow recovery if that cache is unavailable. For a queued row, use `gh issue view NUMBER --repo LifeWorks/GROOVE --json number,title,body,comments,labels,state,updatedAt,url`. Check the quota with `gh api rate_limit`. Read timeline links with `gh api --paginate repos/LifeWorks/GROOVE/issues/NUMBER/timeline` and compare `git log rust-rewrite --grep='#NUMBER\b'` with actual code. Use [366126](reports/9wq/README.md) to locate source and report candidates. No network operations run in the indexing job.
3. Check the original symptom and requested result against the current functions, the relevant change, inputs, receipt, outcome, direct regression and any later contradictions. Inspect [status](STATUS.md), [plan](PLAN.md), [matrix](FEATURE_MATRIX.md), the feature audit and the remaining tasks. Preserve all historical failures. A commit reference or passing unrelated suite cannot justify a closure. Run only a necessary focused check on PBS.
4. For each fix, check ancestry against the published `refs/heads/rust-rewrite`. Leave an English comment with the cause, change, branch, immutable commit and report links, relevant jobs, limitations and release status. Verify the comment before closing, then read the label, state and comment URL back from GitHub. Preserve existing labels. On recovery, first check `resolution_url`, the current comments and the unique `groove-review-` marker. Resume an interrupted close without posting twice. The URL and the recorded effective timestamp identify a completed action.
5. Track each new defect separately after a duplicate search. Reference its issue in the fix commit, push only to `rust-rewrite`, verify it and document the result before closing it. B, C and H remain open. E closes only for verified corrections. G requires a primary issue covering the whole original report. Freeze the release when no open Rust or validation defect blocks the required scope and the other completion criteria are met.

The TSV records paths relative to `rust/`. A leading `../` refers to the repository root. Space-separated commit IDs, sources and report paths belong to that issue only. A dash indicates absent data. `evidence_revision` pins the report tree and `fix_commit` pins the actual correction. `checked_at` records the latest confirmed GitHub update time.
