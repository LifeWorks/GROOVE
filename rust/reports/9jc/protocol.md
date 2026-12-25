# Third common revision after maintenance

Run all producers on `42c7d464e3bd40890cd892277f0cedc67c61342f`.
Use this commit for both solver and driver. [The plan](plan.tsv)
contains the 305 cases in [9ir](../9ir/protocol.md) plus 17 new
jobs. Register the [configuration](config.json) and [references](references.tsv)
before launching any producer.

* Keep the 414 comparisons from 9ig and the same 11 corrected references
  and ten additional tables as 9ir. Compare the #278 contact and both
  addition tables to the original data. Keep 9ir's recorded differences.
  Count 776 serial, 667 functional, 50 spatial, 12 focused rigid tests
  and five population edit tests. The groups overlap.
* Use the two-node rigid scaling study from [9is](../9is/README.md)
  and the conditional partition study from [9iu](../9iu/README.md).
  Keep each duration, placement and binding in the archive. In addition
  to the 11 tables with pre-existing exclusions, only six new tables
  have [exclusions](../../tools/round_profiles.py). Compare all event,
  message, byte, load, collective and physical fields. Recompute the
  two summaries from raw values during both capture and replay. Report
  the four-rank strong and weak results with one and two threads.
* Cover [addition](../9iv/README.md), [turnover](../9iw/README.md),
  [rate edits](../9ix/README.md), [coupled release](../9iy/README.md),
  [RX1](../9iz/README.md) and [conditional](../9ja/README.md)
  [partners](../9jb/README.md). Reuse the original two C++ control
  families and rebuild the edited serial program. Preserve the
  standard results separately from both diagnostic variants.
  Include all five saved restart controls from 9iu, 9iv, 9iw, 9ix and 9jb.
* Require the exact inventory of 453 tables. Report all 16 anticipated
  nonzero exits as such, retain the #208 interval result and record
  every change. File new problems separately after checking for existing
  reports. Keep evidence from any interrupted submissions. A replay of
  a completed statistical run cannot replace its original decision.

Run the preparation job via `rust/pbs/regression_round.pbs` on the
commit containing these instructions. Record all five live scheduling
options at each submission and verify the partial ledger with
`python3 -B rust/tools/round_review.py 9jc --ledger --partial`.
Use `MODE=partial` for checkpoint reviews. Use `MODE=complete` for
the joined capture, then `MODE=replay` at the archive commit for
verification using Git alone.
