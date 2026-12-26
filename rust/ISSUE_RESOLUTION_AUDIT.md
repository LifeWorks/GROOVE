# GitHub issue resolution audit

**26 December 2026 UTC · rust-rewrite.** The [ledger](ISSUE_RESOLUTION_AUDIT.tsv)
covers all **458** issues open at the first snapshot and all **113**
issues opened during the review. Of the opening set, 389 closed and
69 remain open. The later set has 105 closures and eight open
records. GitHub confirms **494 actual closures** and **77 open
records** from 571 tracked issues. No issue was deleted.

| Class | Basis | Total | Reviewed | Closed here | Open |
|---|---|---:|---:|---:|---:|
| A | Fixed and verified | 309 | 309 | 309 | 0 |
| B | Fixed, pending verification | 0 | 0 | 0 | 0 |
| C | Unresolved Rust bug | 0 | 0 | 0 | 0 |
| D | Confirmed C++ upstream bug | 60 | 60 | 0 | 60 |
| E | Test infrastructure or validation | 189 | 189 | 185 | 4 |
| F | Enhancement or scheduled work | 3 | 1 | 0 | 3 |
| G | Duplicate or superseded | 0 | 0 | 0 | 0 |
| H | Insufficient evidence | 10 | 1 | 0 | 10 |

## Delivery impact

- **494 verified fixes** comprise 309 implementation fixes and 185
  verified test or infrastructure corrections. The E count includes
  four open records. No B or C issue remains. No closure relied solely
  on a commit reference, a successful aggregate test or an unverified
  duplicate claim.
- Of 571 records, 560 have an individual source and evidence review
  with the resulting audit label and a comment. The other 11 are held
  under existing scope decisions. They have inventory and state checks
  only. Two are the deferred [#98](https://github.com/LifeWorks/GROOVE/issues/98)
  and [#102](https://github.com/LifeWorks/GROOVE/issues/102). Nine are
  reserved H records. No conclusion of correctness is drawn from them.
- All 60 D records stay open for the original C++ behavior. The
  [functional audit](FEATURE_PARITY_AUDIT.md) records intentional
  differences, proof and the relevant C++ entry points. Its A–E
  categories have different meanings from these issue classifications.
- **Zero identified unresolved Rust defects block the candidate.**
  One open delivery gate remains. The [#101 resolution](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530) records the five distributed stages and their PBS evidence. GitHub still reports OPEN. The outstanding step is confirmation and closure after the final delivery record. Count this as an open tracker, without adding an implementation bug.
  See [the work list](REMAINING_WORK.md), [criteria](DEFINITION_OF_DONE.md)
  and [same-revision report](reports/9aca/README.md).

## Remaining reviewed exceptions

| Issue | Reason to keep open | Required evidence |
|---|---|---|
| [#232](https://github.com/LifeWorks/GROOVE/issues/232) | H. Three-site selective removal lacks a complete stock sphere history. | A complete original reference on the same input or a demonstrated upstream failure. The validated Rust continuations are a separate result. |
| [#246](https://github.com/LifeWorks/GROOVE/issues/246) | E. One MPI launcher reported an abnormal exit after writing the rows. | Establish the launch cause or a durable correction. Accept only clean launches with successful postprocessing. |
| [#247](https://github.com/LifeWorks/GROOVE/issues/247) | E. Individual commands timed out before the PBS limits. | Establish the cause and keep the original logs and completed replacements. |
| [#403](https://github.com/LifeWorks/GROOVE/issues/403) | E. The missing-log reviewer was fixed, the reason 349454 did not start remains unknown. | Scheduler evidence explaining exit −2. |
| [#452](https://github.com/LifeWorks/GROOVE/issues/452) | E. The optional combined diagnostic stopped at 19 of 32 variants. | Keep the partial panel out of the verdict. The required claims use stock controls and the isolated panels. |

## Reading and resuming the audit

The [remote readback](reports/9abu/remote.tsv) and [read-only checks](reports/9abu/README.md)
reconcile one row per GitHub issue. Each closure has exactly one
marker, an English explanation and an immutable report link. Commit
references from the timeline are independent of verified fix revisions.
The `resolution_stage` column distinguishes `reserved`, `review-note`,
`resolution-posted` and `closed`. A published resolution can precede a
state change. Count only GitHub's actual CLOSED records and reuse the
existing explanation on resumption. The report describes work on
`rust-rewrite` before any merge or production release.

1. The initial `gh issue list --repo LifeWorks/GROOVE --state all --limit 600 --json number,title,url,state,updatedAt` returned 458 open records. GitHub CLI GraphQL reads added labels, issue text, comments and linked timeline events in small groups. Reserved records are retained for tracking only. The initial snapshot of 452 detailed records contains 75 comments across 64 issues and 1,169 timeline events, including 824 commit references. #101 and #222 required extra pages. The ledger retains counts and the referenced commit IDs separately from reviewed fix IDs.
2. The local read cache is `target/issue-audit/20261226/`. The issue number, original title, URL and initial timestamp in the TSV allow recovery if that cache is unavailable. For a queued row, use `gh issue view NUMBER --repo LifeWorks/GROOVE --json number,title,body,comments,labels,state,updatedAt,url`. Check the quota with `gh api rate_limit`. Read timeline links with `gh api --paginate repos/LifeWorks/GROOVE/issues/NUMBER/timeline` and compare `git log rust-rewrite --grep='#NUMBER\b'` with actual code. Use [366126](reports/9wq/README.md) to locate source and report candidates. No network operations run in the indexing job.
3. Check the original symptom and requested result against the current functions, the relevant change, inputs, receipt, outcome, direct regression and any later contradictions. Inspect [status](STATUS.md), [plan](PLAN.md), [matrix](FEATURE_MATRIX.md), the feature audit and the remaining tasks. Preserve all historical failures. A commit reference or passing unrelated suite cannot justify a closure. Run only a necessary focused check on PBS.
4. For each fix, check ancestry against the published `refs/heads/rust-rewrite`. Leave an English comment with the cause, change, branch, immutable commit and report links, relevant jobs, limitations and release status. Verify the comment before closing, then read the label, state and comment URL back from GitHub. Preserve existing labels. On recovery, first check `resolution_url`, the current comments and the unique `groove-review-` marker. Resume an interrupted close without posting twice. The URL and the recorded effective timestamp identify a completed action.
5. Track each new defect separately after a duplicate search. Reference its issue in the fix commit, push only to `rust-rewrite`, verify it and document the result before closing it. B, C and H remain open. E closes only for verified corrections. G requires a primary issue covering the whole original report. Freeze the release when no open Rust or validation defect blocks the required scope and the other completion criteria are met.

The TSV records paths relative to `rust/`. A leading `../` refers to the repository root. Space-separated commit IDs, sources and report paths belong to that issue only. A dash indicates absent data. `evidence_revision` pins the report tree and `fix_commit` pins the actual correction. For #60–#66, `title` is the English translation applied on GitHub and `original_title` preserves the previous title. The body, comments, labels and state were checked before and after the title change. For unchanged titles the original is in `title`. `checked_at` records the latest confirmed GitHub update time.
