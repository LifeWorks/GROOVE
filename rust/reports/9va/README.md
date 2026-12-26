# Frozen Rust candidate on rust-rewrite

The [registered plan](protocol.md) is complete for solver
[7a1c86ea24b90a72f7442249af3c839e76d18c6e](https://github.com/LifeWorks/GROOVE/commit/7a1c86ea24b90a72f7442249af3c839e76d18c6e).
The comparison target for the original serial simulator is
[8159fc90](https://github.com/LifeWorks/GROOVE/commit/8159fc90acb159941f596a2b47c04492925f24e6).
The [functional audit](../../FEATURE_PARITY_AUDIT.md) also distinguishes
subsequent C++ corrections. The full plan and test counts were frozen
at `a3a8edb6706524109468f6f84d71ad26d3f6af08`. The sole production
revision was used throughout. Subsequent observation and staging
changes are recorded separately.

## What ran

The [input register](inputs.tsv) reconciles all 96 tracked `.inp` files
in `sample_inputs` and `run_code_tests` at the frozen revision.
Of 92 under `sample_inputs`, 23 primary and 62 secondary entries ran,
two have recorded input blockers, and five are notebook backups.
The four `run_code_tests` entries also ran. Of the five backups, four
are byte-identical to the primary inputs and one changes only
`trajWrite` from 100 to 1,000,000. None is counted as a separate run.
The 89 successful entries include short smoke runs and explicit
configurations. The register lists the absolute start, split and end
iterations, advances during the checked segment, and base input or
special loading options. The 65 two-step secondary checks include
five additions at step 1. The cooperative flat case with `nItr = 2`
checks its only advance after a split at step zero ([#573 and the 374504 replay](../9acd/README.md)). A blocked
entry has zero advances and no split. A backup has no run. See [P0](../9aca/README.md) for the actual durations,
two blockers and the distinct 92 multi-seed returns.

| Record | Outcome |
|---|---|
| [Inventories](inventory/receipts.tsv) | 373251 and 373252 fixed [21 selections](inventory/selected.tsv) from test names. |
| [Plan](plan.tsv), [commands](queue.tsv) and [receipts](receipts.tsv) | 594 of 594 producers finished. 568 returned zero and all 26 planned nonzero statuses returned one. No unexpected final exit or missing producer. |
| [Allocation decisions](scheduling/decisions.tsv) | Selection used eligible resources and backlog across all five pools. The final jobs used capybara 168, maggard 154, zeke 148 and craven 124. The kevlishvili pool was considered with the others. |
| [Initial attempts](attempts/receipts.tsv) | Eight exits of 1 and one exit of 101, preserved with [logs and Issue IDs](attempts/issues.tsv) and [original tables](interrupted.zip). They are additional attempts, separate from the 594 outcomes. |
| [Cargo and producer outcomes](outcomes.tsv) | 373355 passed 1,016 serial checks and 373356 passed 893 functional checks. The selections overlap. Do not sum the test totals as distinct cases. |
| [Additional direct checks](../9abn/README.md) | 373263 and 373265 covered 46 data tests, two edit and continuation paths, original rank inputs, coordinate choice and four final-step cases. |
| [Same-host comparison](../9abm/README.md) | 373255 measured three serial models. Wall-clock C++/Rust ratios are 2.521, 0.790 and 0.550. Keep both regressions and the [rigid trajectory analysis](../9abl/README.md). |
| [Parallel evidence](../9aca/README.md) | [359 stage assignments](priorities.tsv), including P0–P6 and all five stages of [#101](https://github.com/LifeWorks/GROOVE/issues/101). 374483 verified 33 extracts, P10 step sums and file pairs, and free-motion placement and timing. |

[18 driver pins](driver_corrections.tsv) cover the affected wrappers,
including their first use after a sibling failed. Each retains its
original issue and source digests. #566 and #567 cover display of
output schedules and sink ordering. #568 delivers two missing fixtures.
#569 checks the segmented C++ clock. #570 separates supported and
ambiguous stock imports. The candidate executable and registered
comparators were preserved. For [#222](https://github.com/LifeWorks/GROOVE/issues/222),
373327 reproduced the [independent planar reference](../9tr/README.md)
with 994 measured entries, 3,720 queries and 224/224 XYZ frames.
The timeouts of the uncached reference remain recorded.

## Strict comparison and scientific disposition

[374460](reviews/374460.log.txt) captured the original comparison at
`232ffde24642049317889618b792153427cdc6e8`. A Git-only replay
[374461](reviews/374461.log.txt) at `a865a82739c5250102e41e2bb89db091fb94e55e`
reproduced the same result. **Both exited 1.** Of the [944 tables](tables.tsv),
884 matched as bytes, 17 matched under the predeclared excluded columns
and 43 differed in 35 jobs. [The full comparisons](comparison.tsv)
retain every original digest, observed digest and exclusion. The
[reference list](references.tsv), [reviewed changes](updates.tsv)
and [raw delta archive](delta.zip) remain available.

[374477](../9abz/README.md) checked all [nonzero outcomes](nonzero.tsv)
and computed a [field-level record](differences.tsv) for every changed
table. [374486](../9acb/README.md) reproduced that record byte for byte
from the committed files. These checks also preserve #208 at 27/28,
the [independent decision](../9ww/README.md) at 21/21, the stock
overlaps, missing or ambiguous C++ state and repeat or count differences.
The signed-off result includes independently explained failures.
The strict digest verdict remains a failure.

| Changed tables | Evidence | Reason for accepting the observed result |
|---:|---|---|
| 19 | [374000](../9abp/README.md) | #522 changed effective checkpoint periods in 18 tables. The independent reader checked 676 outputs. #497 restored the order of two GUI sink cases across all 11 times. Keep #566 and #567 initial checks. |
| 1 | [374212](../9abr/README.md) | #458 and #569 explain one of 221 GUI exchange records. At the step-4 split, C++ computes a different last digit of the time origin. The native data after the header are identical. All 17 clock records were checked. |
| 4 | [374456, 374458 and 374459](../9abv/README.md) | #448 restores an eligible encounter on the five affected P-state cuts. All 400 unambiguous shared-label returns agree. Preserve all 240 ambiguous refusals, the separate signed subtotal and the two interrupted prefixes under #570. |
| 2 | [374465 and 374466](../9abw/README.md) | A free switch and subsequent contact can occur on step 5. Comparing the parent, fix and candidate distinguishes the earlier suppression from an actual discrepancy in the distributed workers. |
| 14 | [374467](../9abx/README.md) | The #528 correction adds exactly one scheduled transition file in each of 3,562 changed directories. The reviewer hashed 74,489 files and checked the unaffected output against old signatures or retained original directories. |
| 3 | [374469](../9aby/README.md) | #448 accounts for 156 retained B–C histories. The check under #571 separates the earlier and current rate schedules and rule numbering. Keep the failed first check 374468. |

## Reproducing the review

From the repository root, the following read the committed evidence.

```bash
python3 -B rust/reports/9va/inputs.py | diff -u rust/reports/9va/inputs.tsv -
python3 -B rust/tools/round_review.py 9va --check
python3 -B rust/tools/round_review.py 9va --ledger
python3 -B rust/tools/round_priorities.py 9va --check
python3 -B rust/reports/9va/account.py
python3 -B rust/reports/9aca/verify.py
python3 -B rust/reports/9acd/check.py
```

For full Git-only strict replay on a compute node, use the [recorded
replay command arguments](reviews/queue.tsv) and select the queue at
submission time. For example, with `Q` set to the selected queue

```bash
qsub -q "$Q" -o target/pbs-logs/ -v REVISION=a865a82739c5250102e41e2bb89db091fb94e55e,STAGE=9va,MODE=replay rust/pbs/regression_round.pbs
qsub -q "$Q" -o target/pbs-logs/ -v REVISION=a438df52076adeb0eae3971d7173446e7c5bde77 rust/pbs/review_candidate_tables.pbs
```

Expect exit 1 with exactly the recorded 35 changed slots for the first
command. The second must return zero and compare the 43 explanations
exactly. The observer failure [374480](../9aca/374480.log.txt) and
resolution [374483](../9aca/374483.log.txt) under #572 are independent
of the producer and strict review counts. See the [P0–P11 analysis](../9aca/README.md)
for all timing and statistical limits, two unavailable inputs, restart
checks and the stage-by-stage #101 decision.
