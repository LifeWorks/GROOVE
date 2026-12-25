# Tenth common revision after maintenance

Use `7819e46c3574645f3af935060864472a6c8aa0a5` for every solver and production
driver. The [plan](plan.tsv) freezes 517 launches and 16 expected
nonzero exits. [References](references.tsv) and the existing first
414 tables give 835 comparisons. Preserve all earlier data, including
#208 and the 14 repeated sensitivity rows. Select an eligible queue
for each submission by current nodes, free resources and backlog in
maggard, craven, capybara, kevlishvili and zeke. Retain failed attempts
and verify any completed rows against replacements.

* Keep the entire [ninth round](../9pa/README.md). Its strict result
  remains 1 because the fixed compartment selection was 13 and the
  candidate ran 15. The new [selection record](inventory/selected.tsv)
  matches 21 filters against the exact names in the
  [serial and Rayon runs](inventory/receipts.tsv). Check them again in
  the PBS prepare, interim reviews and Git replay. Six totals change,
  for serial, release, space, rigid regions, conversions and directions.
  No earlier reference table changes.
* Repeat the [three point history modes](../9pt/README.md) and
  [original point files](../9pu/README.md) after #396. Retain the
  [two-step](../9px/README.md) and [competing](../9qf/README.md)
  plane paths, their stage edits, initial placement probe, deterministic
  and independent layouts. Include all 128 [original serial paths](../9qj/README.md).
* Keep the [predeclared 17 intervals](../9qi/README.md) and the three
  layouts of 16,384 paired seeds. This brings the ledger to 276 rows
  and 262 distinct comparisons. Count replicated seeds once and keep
  the original decision rules unchanged.
* Repeat [native and text origins](../9qm/README.md) and
  [original competing paths](../9qp/README.md). The poses, counters,
  [pending additions](../9qr/README.md), [gaps in IDs](../9qs/README.md)
  and [passages](../9qt/README.md) have separate references. Preserve
  the known numeric differences between formats.
* Include the [extra assignments](additional_priorities.tsv) when
  mapping P0–P11. Retain two-node scaling, placement, load balance
  and exchange profiles alongside the exact checks.

Run the prepare job and previous Git replay on PBS first. Verify
`python3 -B rust/tools/round_review.py 9qa --ledger --partial` and
refresh both production and review receipts between batches. Use
a separate PBS job for the complete comparison, then replay from
Git on PBS. Keep any new discrepancies and register new defects.
