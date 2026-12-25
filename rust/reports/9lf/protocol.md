# Sixth common revision after maintenance

Pin solver, drivers and rebuilt bridges to
`ac9582b3aca4bbe04e06b0c8233dbac3249c355c`. This includes the reports through
[9le](../9le/README.md). Use [the plan](plan.tsv) with [this configuration](config.json)
and [these references](references.tsv) for all 408 producers and 593
comparisons. Record the available capacity and backlog of all five queues
before each launch. Retain [prior launch receipts](scheduling/prior.tsv)
from 9js (#246 and #324).

* Preserve all 385 entries of [9kq](../9kq/README.md), including
  P0–P11, #101, the 16 expected nonzero exits, 17 timing and placement
  exclusions, the original strict reference exceptions and #208.
  Retain completed scientific decisions even when a limit fails.
  Check 818 serial, 708 functional, 50 spatial, 12 rigid region,
  27 mixed rigid, five population edit, 25 addition and four explicit
  plane tests. These suites overlap.
* Keep the two historical 9ka tables. [346811](../9ks/fresh/receipts.tsv)
  repeated both exactly after #319. For the remaining 14 table
  differences in 9kq use the verified [two-site](../9ku/README.md),
  [rate](../9kw/README.md) and [mobility](../9ky/README.md) references.
  Require both the original summary and the five new per-step histories
  on archive replays. Preserve all five original errors (#325).
  Require the full worker table including the former #322 prefix.
* Add 23 producers. Include the [terminal plane replay](../9jq/README.md)
  after the three frozen snapshots. Retain continuum and serial checks
  independently. Check the crowded fiber comparison, its decisions,
  forked histories, two-site mobility audit, two short-condition runs,
  intermediate rate histories, released positions and raw component
  review from Git.
* Check both spellings of the additions with reused catalytic changes
  and delayed free switches. Include both [9kx](../9kx/README.md) volumes
  and the [9la](../9la/README.md) sphere with its original retry history.
  Require the [9kz](../9kz/README.md) and [9lb](../9lb/README.md) MPI
  comparisons with independent rank layouts. Preserve #327–#329.
* Compare the three explicit plane layouts under both schedules,
  including the full converted parent, every serial verdict and the
  coordinates used for each seed. Preserve the earlier #330–#334
  failures in their respective reports.

Before starting producers run the preparation and replay the original
9kq ledger on PBS. Expect its 20 changed decisions and exit 1. Use
`python3 -B rust/tools/round_review.py 9lf --ledger --partial`
between batches. Record interrupted attempts separately and repeat
only incomplete launches. After the last job check the ledger without
`--partial`, capture all tables, profiles and decisions and repeat the
audit from Git using `rust/pbs/regression_round.pbs`.
