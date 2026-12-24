# Common revision after distributed rigid rate changes

Use `32fab5485c93f0cb705c2c1e7df7ce740ee4d2be` for all solver
and initial driver variables. The [plan](plan.tsv) and [additional controls](references.tsv)
were committed at `90d5957` before production. [335428](reviews/335428.log.txt)
replayed the original archive with the shared review code. [335429](reviews/335429.log.txt)
checked all 424 references and restored a mix of reused and new payloads.

Keep 265 main jobs, seven timing and worker supplements, 25 post-maintenance
extensions and eight new jobs. Expect the original 16 nonzero exits and
retain them as failures. Use exact numerical tables and the same eleven
timing, resource and placement exclusions as [9ig](../9ig/README.md).
Record all changes relative to that round independently. The updated
test totals are 765 serial, 660 functional, 47 spatial and five in the
`edits` subset, including all original names under #264.

* For the eight [9in](../9in/README.md) cases also compare to the 11 tables
  captured after #273, #275 and #276. This includes both versions of
  each planar result. Keep the earlier verdicts and new hashes visible.
* Check eight [rigid tests](../9iq/README.md), [35 baseline segments](../9ii/README.md),
  the [three 8,192-seed samples and 13 intervals](../9il/README.md),
  [216 serial returns](../9im/README.md), the [396 segments per geometry](../9io/README.md),
  [five region replay segments](../9ip/README.md) and
  [90 rate segments](../9iq/README.md). These add ten exact tables.
  The original nine statistical comparisons still include #208.
  The rigid study uses independent pairs and its own registered criteria.
* Recheck enabled queues, waiting counts, free CPU fractions and fit
  for each submission. Keep the launch history for #246, review any
  new interruption and repeat only unfinished comparisons with the
  identical inputs and resource limits. Resolve the 19 dependent jobs
  using successful producers from this campaign. Review the availability
  of their actual outputs before submitting children.

### Driver correction during collection

[335449](attempts/335449.log.txt) stopped before running any test with
exit 101. The isolated source list omitted the rigid test module.
For [#277](https://github.com/LifeWorks/GROOVE/issues/277) keep both
the original attempt and the [corrected driver pin](driver_corrections.tsv).
Use `DRIVER=1b29a79ce3a34c23d5a1f298f187db8f54dbdd42` for the
replacement space job only. The driver adds test inputs to the archive.
The solver and tests, launch counts, placement, requested resources and
reference digests stay fixed. Verify the driver's Git ID in the log
and file digest in the archived manifest in addition to the frozen plan.

Use `python3 -B rust/tools/round_review.py 9ir --check` to verify the
[configuration](config.json). After refreshing [receipts](receipts.tsv),
verify the current ledger with
`python3 -B rust/tools/round_review.py 9ir --ledger --partial`.
Use the [PBS reviewer](../../pbs/regression_round.pbs) with
`STAGE=9ir`, the committed receipt revision and `MODE=partial` or
`MODE=complete`. Preserve original logs and tables by their SHA-256
digests. Store only new payloads in `delta.zip` and reconstruct with
[9ig/raw.zip](../9ig/raw.zip) for a Git-only `MODE=replay` pass.
