# Final acceptance candidate

This is a single milestone run. The initial registration is at `ee7c9557`. The accepted solver for submission and its default production driver are pinned below. Record the full SHA in `config.json`, the inventory ledger, each PBS command and the final report. Keep the branch `rust-rewrite` separate from the default branch.

## Registration before running

* Carry the entire [9ua producer set](../9ua/plan.tsv) into the final plan. Retain 594 producer slots, 944 reference tables and all 26 planned nonzero statuses. Keep the original histories and the prior partial run. No comparison may be replaced with a newly generated baseline.
* Use one serial and one Rayon inventory to compute the same [21 Cargo selections](../9ua/inventory/selected.tsv) from the actual candidate. Fix selection counts before submitting the producers. These two inventory jobs are separate from producer outcomes.
* Require the P0–P11 index and [#101](https://github.com/LifeWorks/GROOVE/issues/101) checklist. Include the original 27/28 and independent 21/21 P11 ensembles using the [unchanged decisions](../9ww/README.md). Report actual timing, placement, load balance and communication for P4/P6/P11. Run the same-node [three serial comparisons](../9abi/protocol.md) separately from parallel scaling.
* Reuse the source audit and historical checks for unchanged paths. Include the two downstream and MPI return drivers [9abg](../9abg/README.md) and [9abh](../9abh/README.md) at the candidate, with the matching original binaries. The complete suite also includes their Cargo tests. Keep these two direct checks apart from the 594 existing producers. Preserve end-to-end package, fresh input, continuation and data consumers. The final report must explicitly identify short smoke tests, blocked inputs, independent references and the known differences.
* Review failures individually. Keep started attempts, interrupted output and original job IDs. For scheduler or driver errors repeat only the affected slot after diagnosis. For an observed solver problem, open an independent issue after checking the existing queue, correct it, identify the affected scope and validate it against the same fixed criteria. Do not start periodic rounds.
* Compare against the immutable reference manifests, preserve raw tables, rerun the review from the committed artifacts and account for all differences. Close #101 only after the candidate evidence supports every P7–P11 condition. Issue resolution continues in parallel, including verification that no unresolved Rust delivery blocker remains.

## Production revision before submission

The first [serial measurements](../9abi/README.md) exposed #564 and #565. No main producer was submitted at that revision. [373153 and 373222](../9abk/README.md) verified the correction with byte-identical outputs. The [clock protocol](../9abi/protocol.md) and all inputs were held fixed. [373255](../9abm/README.md) repeats the comparison and [373263, 373265](../9abn/README.md) repeat both reader checks.

Freeze solver and driver at `7a1c86ea24b90a72f7442249af3c839e76d18c6e`. Serial 373251 and Rayon 373252 [completed](inventory/receipts.tsv). All [21 selections](inventory/selected.tsv) match the plan, including 1,016 serial tests, 893 functional tests and 75 spatial tests. Only the eight increased counts changed from 9ua. The [594 slots](plan.tsv), [944 table references](references.tsv), expected failures and priorities are retained. No replacement of earlier evidence.

## Driver corrections during production

Keep the candidate solver and all original comparison hashes frozen. The [attempt ledger](attempts/issues.tsv) preserves the six initial failures, including their PBS receipts and logs. The [driver ledger](driver_corrections.tsv) pins both the PBS wrapper and the Python observer from commit `336c1a864fad4c1cd772c8c5dfc2038fe380d872`. Its solver, GUI, fixtures and PBS wrappers are identical to the registered production revision.

* [#566](https://github.com/LifeWorks/GROOVE/issues/566) applies the effective restart period from [#522](https://github.com/LifeWorks/GROOVE/issues/522) to the domain output comparison. The input requests 8 with observations every 3 steps. It yields a period of 6. Require the exact directory set for each segment, taking the union with any stream periods and the endpoint. The sparse failure 373816 also identifies the same assertion for the five remaining layouts before launch. They use identical flags with one additional geometry selector. The ledger checks these arguments and the shared script explicitly.
* [#567](https://github.com/LifeWorks/GROOVE/issues/567) requires correctly ordered GUI sink coordinates after [#497](https://github.com/LifeWorks/GROOVE/issues/497). Keep both stale header observations and the terminal repetition. Record the original and corrected tables separately.

* [#568](https://github.com/LifeWorks/GROOVE/issues/568) preserves failed build 374184. Its test binary now reads two extra fixtures. Stage the same tracked fixture tree for all five users of `legacy_domains.pbs` at driver `fdf66c6e5d5d8efa23c10b33ccf2f963036fd445`. Jobs 374213–374217 each passed all nine selected tests and all 36 output tables match the old hashes.
* [#569](https://github.com/LifeWorks/GROOVE/issues/569) preserves 374168 and pins the GUI comparison at `0ee0efe203a24a37cfbecaa1b722d2c2da0c02c9`. Require the exact C++ segment times, writer, enclosed format and step when the return needs a v53 clock, with the original checks on enclosed data. In 374212 only the `release` step-4 return changes its two representation fields relative to 360294. Keep that difference and the [independent evidence](../9abr/README.md) in the review.

The attempt ledger now has eight initial failures. Driver exceptions cover only the declared files, with the candidate used for all solver and test sources.
