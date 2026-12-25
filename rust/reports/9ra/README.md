# Eleventh common regression after maintenance

All [529 planned jobs](plan.tsv) have [final receipts](receipts.tsv)
on solver `fb8cc61cd59f6414a753d693b56b6892c4dbd545`. Of these, 505 exited 0,
21 have their expected nonzero status and 3 stopped unexpectedly.
PBS ran 245 on capybara, 41 on craven, 88 on maggard and 155 on zeke.
All 21 [test selections](inventory/selected.tsv) matched their planned
counts, including 924 serial, 804 release and 67 spatial. These suites
overlap. The [P0–P11 index](priorities.tsv) has 244 assignments.

The [strict comparison](reviews/357940.log.txt) and [Git replay](reviews/357965.log.txt)
both exited 1. Of [850 expected tables](comparison.tsv), [849 were
produced](tables.tsv). Of these 825 match byte for byte, 17 match with
their predeclared exclusions and seven differ. The missing table makes
eight changed comparisons across [seven jobs](decisions.tsv).

| Jobs | Original result | Independent evidence on the same solver |
|---|---|---|
| 353833 and 356580 | Flat parent and replay stopped on PB1, three changed files (#415) | [9sh](../9sh/README.md) derives the expected order, recovers all 32 parents and both histories and keeps the 16 unresolved high-rate returns under #222. |
| 355491, 355508, 355522, 355554 | Four worker tables changed, all four jobs exited 0 | [9tj](../9tj/README.md) checked all 4,686 archived files. The changes are 124 paired PB1 writes and 12 restored native edge sequences. |
| 357867 | Original mixed reader stopped before writing return.tsv (#427) | [9tg](../9tg/README.md) reproduces 1,728 expected rows, including all six prior exclusions. |

Keep these strict decisions. [9th](../9th/README.md) preserves the
first worker diagnostic and #429. The priority index records the
missing output separately from its expected comparison (#428).

## Interruptions and statistics

The [eight earlier attempts](attempts/issues.tsv) include five under
#247 and three under #246. All five [partial tables](prefixes.tsv)
match the prefixes of the replacement jobs. The original logs and
partial tables are in [interrupted.zip](interrupted.zip).

The [registered intervals](statistics.tsv) pass 275/276. The 14 rows
from 9nl reuse the 9nj samples. Of 262 distinct comparisons, 261 pass.
The mixed-plane population in 354952 remains outside the original
limit under #208. Retain that result alongside the separate 21/21 in
354968. A repeated run with the same seeds gives no additional sample.

## Two-node measurements

[Reactions](reactive/summary.tsv) and [rigid bodies](rigid/summary.tsv)
both used n048 and n049, AMD EPYC 7662. Four ranks use both nodes.
Speedup uses the single-rank median with the same thread count per rank.

| Model | Workers per rank | Four-rank strong median ms | Speedup | Efficiency | Communication | Wait | Peak load / mean | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Reactive points | 1 | 805.183 | 2.2628 | 56.57% | 31.874% | 31.366% | 1.0430 | 57.09% |
| Reactive points | 2 | 1325.048 | 1.1269 | 28.17% | 54.493% | 54.046% | 1.0430 | 40.73% |
| Rigid | 1 | 898.315 | 0.3133 | 7.83% | 85.756% | 84.856% | 1.2734 | 62.81% |
| Rigid | 2 | 127.335 | 1.4475 | 36.19% | 60.346% | 56.725% | 1.2734 | 53.46% |

Four-rank single-thread rigid repetitions range from 153.790 to
1639.749 ms. Compare the per-rank [steps](rigid/steps.tsv) before
attributing that spread to algorithmic work or placement.

## Reproduce

Choose the least busy available eligible queue in `Q`. The PBS replay
should verify the evidence, then return 1 for the seven changes.

```sh
python3 -B rust/tools/round_review.py 9ra --check
python3 -B rust/tools/round_review.py 9ra --ledger
python3 -B rust/tools/round_priorities.py 9ra --check
python3 -B rust/tools/test_round_priorities.py
qsub -q "$Q" -v REVISION=d3d63bbbdcdb6b8485a8c2ffd4de75e4cf0f27f6,STAGE=9ra,MODE=replay rust/pbs/regression_round.pbs
```
