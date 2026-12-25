# Eleventh common revision after maintenance

Pin solver and production driver to `fb8cc61cd59f6414a753d693b56b6892c4dbd545`.
Run all [529 jobs](plan.tsv) against 850 reference tables, including
21 expected nonzero outcomes. Preserve each job's actual exit, individual
differences and raw files, including output from interrupted launches.
Keep the [tenth round](../9qa/protocol.md) and its strict result intact.

* Require the [34 reviewed changes](../9sb/replacements.tsv) to match
  both 352492 and the final 9qa comparison. Use all seven raw 9qa
  rigid and balance tables, including placement for the rigid profile.
  Keep earlier timing exclusions and require the corrected collective
  agreement checks. Compare all other physical and scientific results
  as before, including #208, 276 interval rows and 262 distinct decisions.
* Keep [220 segments](../9qv/README.md) from box and spherical edited
  origins. Require the same distributed runs, suffixes, saved frames
  and mutations. Tie the [additional assignments](additional_priorities.tsv)
  to their P0, P5 and P8–P10 checks.
* Repeat the [contact imports and returns](../9re/README.md), [successive
  edits](../9rf/README.md), [binding order](../9rl/README.md), mixed pairs
  [with](../9rs/README.md) and [without](../9rm/README.md) free changes
  and [shared counts](../9ry/README.md). Repeat all three original reader
  comparisons [9rn](../9rn/README.md), [9rt](../9rt/README.md) and
  [9sa](../9sa/README.md). Keep original overlap refusals and ambiguous
  totals. The five additional strict exits of 1 remain visible.
* Check the [candidate inventory](inventory/selected.tsv) using both
  successful PBS logs before production, at each review and during Git
  replay. Allow the scheduling adjustment for repeated earlier MPI
  interruptions only for the [recorded scripts and queues](scheduling/prior.tsv).
  Preserve all five live resource measurements at submission.

Use a PBS prepare job and a replay of 9qa before production. Verify
`python3 -B rust/tools/round_review.py 9ra --ledger --partial` and
refresh production and review receipts between batches. Run the full
comparison and its Git replay in separate PBS jobs.
