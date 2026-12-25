# Fourth common revision after maintenance

Use `57a03f8b7993091074a7b47917f00f1c3f0ea8a1` for the Rust solver, C++ reference builds and drivers.
Freeze [the plan](plan.tsv), [comparisons](references.tsv) and
[configuration](config.json) before submission.

* Retain the 322 producers from [9jc](../9jc/protocol.md), its 16
  anticipated nonzero exits and 17 timing and placement exclusions.
  Preserve every earlier difference. Use the two verified [9jn](../9jn/README.md)
  turnover tables for the corrected contact decision, keeping the
  original results in [9iw](../9iw/README.md). Require 790 serial,
  681 functional, 50 spatial, 12 rigid region, five population edit
  and 20 mixed body tests in the respective overlapping groups.
* Add 33 producers from 9je through 9jv. Include state changes, directed
  births and losses, conditional contacts, edits, rank changes and
  independent recovery from Git. Replay [9jo](../9jo/README.md)
  using the completed grids and test the progress output. Keep the
  longer [9jq](../9jq/protocol.md) calculations separate from this round.
  Preserve #222, #229 and #243. Do not count the two geometry controls
  or diagnostic builds as new independent samples.
* For [9jv](../9jv/protocol.md), require fresh outputs from the
  [9jt](../9jt/README.md) directed serial bridge on this revision
  before checking 4,032 frame decisions and 2,112 numbered structures.
  Preserve the untagged reference, diagnostic variant and #164 motion
  results. Retain [#303](https://github.com/LifeWorks/GROOVE/issues/303)
  separately from the original header behavior.
* Compare 506 tables across 355 jobs. Preserve #208 and every
  completed statistical verdict. Capture node and timing data, compare
  physical and transport fields and recompute performance summaries.
  Record all scheduling choices, unexpected failures and interrupted
  attempts. Use the preparation, partial, complete and Git replay modes
  of `rust/pbs/regression_round.pbs` as in 9jc. Verify the ledger using
  `python3 -B rust/tools/round_review.py 9js --ledger --partial`
  until the inventory is complete.
