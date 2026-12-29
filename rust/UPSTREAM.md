# Tracking NERDSS from GROOVE

## Studio reference for 0.6.0

Keep the ioNERDSS 2.2.5 reference fixed at `763dfe8c`. The
[API mapping](IONERDSS_API_MAPPING.tsv), [13 original notebook hashes](reports/io05/audit/tutorials.tsv)
and [conversion results](reports/studio06/migration/) are the baseline
for spotting a later upstream interface change. The [dependency audit](STUDIO_DEPENDENCY_AUDIT.md)
tracks each provider route separately. New upstream features require a
separate assessment before changing the compatible provider pin.

## Reviewing a later release

Keep [the frozen ioNERDSS register](IONERDSS_UPSTREAM_TRACKING.tsv)
and [solver register](UPSTREAM_TRACKING.tsv) under version control.
Record the tag and commit separately. Compare the package tree, API
definitions, dependencies, tutorials and tests. Map real behavior changes
to the [feature matrix](IONERDSS_FEATURE_MATRIX.tsv). A documentation-only
change needs no solver regression. For a new discrepancy, check existing
open and closed GROOVE issues before reporting it with a minimal original
input, expected result, actual result and upstream reference. Preserve
a corrected behavior with independent evidence and an explicit migration
note. Only change the reference as a deliberate compatibility decision.

## ioNERDSS 2.2.5 freeze

[Both upstreams](IONERDSS_UPSTREAM_TRACKING.tsv) and the
[manual inventory](reports/io05/audit/README.md) were checked on 2026-12-29.
Run `python3 -B rust/tools/ionerdss_upstream.py --online` to compare
the GitHub release, Git refs and PyPI wheel with the pin. Keep later
releases as separate reviews. The existing NERDSS range tool below
continues to track the solver. [GROOVE integration issues](reports/io05/delivery/issues.tsv)
record the compatibility fixes independently of upstream changes.

Keep the maintained Rust history and the official [NERDSS repository](https://github.com/JohnsonBiophysicsLab/NERDSS)
separate. Preserve the [original reference](../docs/legacy-cpp.md) and
the [0.1.0 distribution](reports/9ack/README.md). New comparisons use
pinned upstream Git objects extracted into individual PBS job directories.
The optional [ioNERDSS project](https://github.com/JohnsonBiophysicsLab/ionerdss)
is a source of input and downstream interface changes. See the
[reference package tree](IONERDSS.md#reference) and
[reader comparisons](reports/ionerdss/README.md) before changing baselines.

## Last reviewed version

[GROOVE 0.5.0](releases/v0.5.0.md) keeps the [reviewed scope](FINAL_ACCEPTANCE_REPORT.md)
through `64827a11` on `nerdss-optimized-1.4`. The [0.3.0 comparison](reports/9agk/upstream-refs.txt)
checked master and the optimized 1.3 and 1.4 branches. The [previous inspection](reports/9adw/upstream-refs.txt)
records all eight branch heads and the tags then visible. Use the
[register](UPSTREAM_TRACKING.tsv) to check earlier decisions, including
the three [known peer differences](ISSUE_RESOLUTION_AUDIT.md#remaining-reviewed-exceptions).
If the reviewed tip is unchanged, check for new lines or relevant issues
and keep the accepted evidence. No periodic simulation is needed.

## Inspect new work

From a full GROOVE checkout, check the URL before adding the remote.
These commands read remote history without merging it into a Rust branch.

```bash
git remote -v
git remote get-url upstream || git remote add --no-tags upstream https://github.com/JohnsonBiophysicsLab/NERDSS.git
git ls-remote --symref upstream HEAD 'refs/heads/*' 'refs/tags/*'
git fetch --no-tags upstream
python3 -B rust/tools/upstream.py --check-git
```

The [inventory](reports/9acl/README.md) pins the original master, the
1.3 reference tag's commit and the 1.4 commit. Use [the status file](UPSTREAM_STATUS.md)
to select the last inspected commit **for the branch under review**.
Confirm where a new development line branches before picking the range.
For example, to check the current 1.4 line after the first inventory run

```bash
old=64827a11f86a2fa13a4e40499dbbb7d33f4d6f41
tip=$(git rev-parse upstream/nerdss-optimized-1.4)
git merge-base --is-ancestor "$old" "$tip" &&
  python3 -B rust/tools/upstream.py --range "$old" "$tip"
git diff --stat "$old" "$tip" -- EXEs include src sample_inputs run_code_tests benchmarks docs
```

A header alone means there are no new commits in that range. If the
histories diverge, inspect both parents and the merge base before moving
the review marker. Work from the local graph, including nested merges,
direct commits and post-merge edits. Review changed blocks in source,
the upstream tests, CLI, input examples and the [branch notes](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/docs/nerdss_optimized.md).
A PR title or a matching commit message is insufficient.

## Decide and verify

1. Check new branch heads and releases weekly or when notified. Review
   accumulated changes monthly and on a major release. Assess a credible
   scientific correction when reported. These are manual maintenance
   suggestions. No background job or periodic simulation is required.
2. Record every incoming SHA under its integration in a dated report.
   Map changes to an observable behavior in the [register](UPSTREAM_TRACKING.tsv).
   Keep earlier inventories immutable. One review group may cite several
   PRs. An integration can affect more than one group. Use the full
   NERDSS URL for upstream numbers and GROOVE issue numbers for Rust work.
3. Check source paths and existing PBS evidence first. Use `existing`
   for demonstrated earlier behavior within its stated limits,
   `pending` while work or evidence is missing, and `verified` for a
   delivered increment with a pushed revision and direct test evidence.
   Use `reference` for upstream-specific implementation or documentation,
   `deferred` for optional improvements and `reserved` for existing scope
   reservations. Never count a deferred or reserved entry as verified.
4. Search GROOVE issues before opening a separate English tracking issue.
   Implement changes on a dedicated branch from `main`, cite the issue in the commit,
   and verify the smallest relevant named workload. Follow the
   [queue policy](TESTING.md#queue-selection) for all builds and simulations.
   Keep original outputs. Compare identical streams exactly and use
   independent observables or predefined statistics for different streams.
   Retain established Rust corrections when the historical reference is wrong.
5. Publish the issue evidence after pushing the change, reconcile the
   [issue ledger](ISSUE_RESOLUTION_AUDIT.md) and close only verified items.
   Advance the compatibility claim only for covered behavior. Keep the
   [status](UPSTREAM_STATUS.md) current even when the work is incomplete.

For a closed issue, keep the verified row's `rust_revision`, `rust_paths`,
`evidence` and `pbs` tied to its published resolution. Cite later runs and
related files in the decision and the new report. See the [#636 example](reports/maintenance/register-020.md).
Before committing a register update run both checks on the same worktree.

```bash
python3 -B rust/tools/upstream.py --check
python3 -B rust/tools/issue_resolution.py --git origin/main
```

The first check works offline without a separate NERDSS clone. The second
checks the published baseline against the local `origin/main` ref after
fetching GROOVE. If the ledger includes fixes on a development branch,
use its pushed tracking ref for `--git` instead. Use `--frozen` with
`upstream.py` to print the original ranges. Preserve both for future
reviews and record the new pair of exact commits independently.
