# Eighth common revision after maintenance

Pin all solvers and drivers to `8478e0bc92ed63c8eeab7893687a41dbd0fb3c45`. The
[plan](plan.tsv), [configuration](config.json) and [reference list](references.tsv)
cover 468 production and control jobs with 712 table comparisons.
Select from maggard, craven, capybara, kevlishvili and zeke at
submission time using free resources and backlog. Mark interruptions
and retries separately from both expected and unexpected scientific
results. Keep the [P0–P11 additions](additional_priorities.tsv).

* Retain [9mg](../9mg/README.md) with its 433 planned jobs, 16 nonzero
  exits, 17 timing and placement exclusions, four two-node jobs,
  existing original exceptions and #208. Update only the two
  surface-prefix expectations under [#367](../9nf/README.md).
  Keep both archived comparisons. Check 870 serial, 758 functional,
  35 plane and 13 compartment tests with overlap. All 13 names of
  [348000](../9mg/selection.tsv) appear in [348047](../9nt/ci/348047.log.txt).
  Keep the other counts and the original #370 decision.
* Add the [9mi](../9mi/README.md) serial and regional pairs, the
  four recorded [plane-first cases](../9mm/README.md), the corrected
  [cascade audit](../9mt/README.md) and both [repartition](../9mw/README.md)
  and [addition](../9mx/README.md) experiments. Preserve all earlier
  failed launches and missing stock results.
* Repeat the two [9ne](../9ne/README.md) schedules, both unequal
  rate controls, their [stock and diagnostic traces](../9ng/README.md),
  [regional continuations](../9nh/README.md) and the [third reaction](../9ni/README.md).
  Compare all three rank layouts in [9nj](../9nj/README.md) and
  [9nl](../9nl/README.md), [128 original](../9nk/README.md) and
  [209 selected](../9nm/README.md) controls plus [65 ordered retries](../9no/README.md).
  Preserve all 259 interval rows. The 28 additional rows cover 14
  endpoints twice with the same regional draws. The distinct
  endpoint count rises from 231 to 245 when the second serial reference
  is displayed separately.
* Include all three [9nr](../9nr/README.md) speeds. For the slow speed
  use [9ns](../9ns/README.md) with the 9nr stock tables and two extra
  counter and distance checks. Keep the diagnostic rebuild independent.
  Include the [late releases](../9nu/README.md), [two regional origins](../9nv/README.md)
  and [moving pair](../9nw/README.md). The 9nh stop case covers the
  old step-one origin. Keep #376 and #379 visible.

Before submission run the PBS prepare check and replay 9mg. Expect
the archived 9mg strict comparison to return 1 for the recorded three
changes. Only the new decision checks use the updated references.
Between batches use `python3 -B rust/tools/round_review.py 9oa --ledger --partial`
and compare completed results via PBS. At completion compare all
tables, preserve the profiles and repeat the review on PBS from Git.
