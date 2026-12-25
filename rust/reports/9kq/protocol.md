# Fifth common revision after maintenance

Use `0e94f674bb970bbbe1104bd624882addc7907991` for the solver, rebuilt references
and drivers. Freeze [the plan](plan.tsv), [comparisons](references.tsv)
and [configuration](config.json) before submitting producers.

* Keep the 355 controls from [9js](../9js/README.md) and add 30.
  Require the 806 serial, 696 functional, 50 spatial, 12 rigid region,
  26 mixed-body, five population-edit and 18 batch-metadata tests.
  The groups overlap. Keep all P0–P11 decisions, #101 and #208,
  the 16 expected nonzero exits and the same 17 timing and placement
  exclusions. Do not replace a completed statistical result.
* Apply the tracked serial visit order of [9jx](../9jx/README.md) to
  the three turnover bridges. Keep their untagged outcomes and verify
  the 4,032 frame decisions and 2,112 numbered structures using the
  fresh serial bridge from this revision. Use this bridge for the
  added tracked mixed-body histories. Keep the earlier comparisons
  for #164 and the uncorrected spherical samples for #308.
* Add independent losses and several sources, signed counts, releases,
  repeated edits, v48 and NRAM5, the first and second batches and
  independent replay on new rank grids. Preserve [9kg](../9kg/README.md)
  and [9ki](../9ki/README.md) alongside the fixed population controls.
* Reproduce the 172, 217 and 241 row frozen [plane samples](../9jq/fifth/README.md)
  without sampling the live 336508 cache. Keep #222, #229, #243 and
  the original failed review for #317 separately.
* Generate the 192 wall histories before the twelve proposal traces
  and four panels with all 1,728 internal cuts. Require the exact
  [9kp](../9kp/README.md) output tables, preserving strict XYZ
  differences and the original 26 import failures. Keep the 96 centered
  controls and the ordinary sphere. Verify the Git evidence independently.
* Compare 551 tables in total. Capture scheduling choices, interruptions
  and performance data. Use the preparation, partial, complete and Git
  replay modes of `rust/pbs/regression_round.pbs` as in 9js. Check
  `python3 -B rust/tools/round_review.py 9kq --ledger --partial`
  between batches. Remove `--partial` after the last required job.
  Keep all unexpected results alongside their original attempts.

[Prior launches](scheduling/prior.tsv) list the three #246 failures of
`domain_assemblies.pbs` on maggard in 9js. The [first ledger review
at 286 submissions](scheduling/fourth-rejection.log.txt) lacked a way to
resolve them for 346195 (#324). Verify their job order, issue, script,
actual queue and nonzero terminal receipts from 9js. Keep all decisions
unchanged and count no earlier failure in the 9kq interruptions.
