# Twelfth common revision after maintenance

Pin solver and production driver to `22a1bed58ace805c205d9b6ddaf94f7d0d4adeb7`.
Run all [555 jobs](plan.tsv) against 879 reference tables including
23 planned nonzero outcomes. Require the [21 test selections](inventory/selected.tsv)
at each review. Preserve every receipt and attempt, including incomplete
runs and their prefixes.

* Keep the [eleventh round](../9ra/README.md) and its seven changed
  decisions. For the next comparison use [9sh](../9sh/README.md) for
  PB1 parent hashes and require unchanged requests, rows and replay.
  Use [9tj](../9tj/README.md) for the four verified point worker tables.
  Require the original [9rn](../9rn/README.md) reader table after the
  [independent replay](../9tg/README.md) of all 1,728 outcomes.
* Include [9sf](../9sf/README.md) rate order through repeated edits,
  [9sn](../9sn/README.md) mixed counts and sizes, and [9sp](../9sp/README.md)
  transition clocks. Keep the [rejected subtotals](../9sq/README.md)
  alongside [9sr](../9sr/README.md) and [9ss](../9ss/README.md) with
  independently supplied counts.
* Check both [9tb](../9tb/README.md) exchanges including the two strict
  exits and unchanged rejections. Compare the three [9sx](../9sx/README.md)
  layouts, [9sz](../9sz/README.md) mixed directions and [9tc](../9tc/README.md)
  two-lipid directions. Verify [9td](../9td/README.md) repeated changes
  and [9tf](../9tf/README.md) distributed rate histories.
* Keep [9sb](../9sb/replacements.tsv) and all original measurement exclusions.
  Check the two-node profiles, rigid collective agreements, correlated
  placement and the 276 scientific intervals (262 distinct). The separate
  validation decision for #208 still uses the original limits.

Use live queue load at each submission. Keep the same [prior evidence](scheduling/prior.tsv)
for the limited repeated MPI startup failures. Prepare and replay 9ra
on PBS before production. Check the [job assignments](additional_priorities.tsv)
against all twelve stages. Run the full comparison and its Git-only
replay separately. For local bookkeeping use
`python3 -B rust/tools/round_review.py 9ta --ledger --partial`.
