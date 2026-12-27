# C++ maintenance decisions on 27 December 2026 UTC

The [legacy snapshot](https://github.com/LifeWorks/GROOVE/tree/legacy-cpp-final)
points to the merged Rust delivery at
[0b2fe8e9](https://github.com/LifeWorks/GROOVE/commit/0b2fe8e9f0bf6c094efadc820ae33c0540df8092).
The [original readback](../9abu/remote.tsv) records 496 completed issues
and 76 open. The [current ledger](../../ISSUE_RESOLUTION_AUDIT.tsv)
and [maintenance table](closures.tsv) record 57 additional closures
between 07:24:52 and 07:30:33 UTC. The [GitHub check](live.log.txt)
found 496 completed, 57 not planned and 19 open.

## What changed

The 60 open D records had the original `audit: cpp upstream` label.
The maintenance decision covered the 56 reports about the original
implementation and the diagnostic report #453. Shared inputs and
historical data (#459, #529 and #530) were excluded. The three
excluded records retained their titles, descriptions, comments, labels,
update times and open states.

For each of the 57 records, the original review was verified before
adding the `legacy-cpp` label and one English maintenance comment.
After checking the links and the unique marker, the issue was closed
with reason `NOT_PLANNED`. GitHub returned the same title, description,
original comments and original labels. The [table](closures.tsv) contains
the new comment link and readback fields for each changed issue. Its
timestamps are UTC. The original audit comment remains in `resolution_url`.

Only `current_status`, `remaining_work`, `checked_at` and `resolution_stage`
changed in the 57 ledger rows. The original class D and any partial
corrections remain intact. Earlier acceptance reports describe the
state before the change. The [maintenance policy](../../../docs/legacy-cpp.md)
explains the code and data that were retained.

## Verify from the repository root

```bash
git fetch origin main
git fetch origin tag legacy-cpp-final
git rev-parse 'legacy-cpp-final^{commit}'
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/issue_resolution.py --git origin/main
gh api rate_limit
python3 -B rust/tools/issue_resolution.py --git origin/main --live
```

The verifier compares the two snapshots, checks source and report paths
at their recorded revisions, and optionally reads GitHub via the CLI.
The live check includes the reason, label and distinct notice for each
maintenance closure. It never writes to GitHub. An inventory or timestamp
change after this snapshot calls for review before updating the ledger.
Preserve the original evidence and both comment URLs. A new Rust failure
needs its own reproduction and issue after a duplicate search.

## User workflow check

The [short example](../../../README.md#build-and-run) used the existing
release binaries from [PBS 373466](../9aca/README.md) at `7a1c86ea`.
The input check succeeded. A 108-particle run resumed at step 17 and
produced the same native checkpoint at step 39 as a continuous run.
A direct comparison of the joined and continuous count files differed
because the split adds one observation between scheduled writes.
The joined rows occurred at steps 0, 17 and 39, with a single copy of
step 17. The continuous run had steps 0 and 39. Both shared observations
matched. This is the [documented behavior](../../DOWNSTREAM.md#joining-consecutive-restart-segments).
No solver changes or new regression jobs were needed.
