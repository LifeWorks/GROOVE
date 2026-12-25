# Second post-maintenance common revision

The [protocol](protocol.md) pins `32fab5485c93f0cb705c2c1e7df7ce740ee4d2be`
and 305 comparisons. All [305 final receipts](receipts.tsv) are terminal.
288 exited zero and 17 exited one. Keep the 16 nonzero controls from
[9ig](../9ig/README.md) and the additional #278 failure. Separately,
[335449](attempts/335449.log.txt) failed to build the spatial test
because the test package omitted a module [#277](https://github.com/LifeWorks/GROOVE/issues/277).
335508 used the [registered packaging change](driver_corrections.tsv)
and passed 47 spatial tests and 93 MPI frames with the original solver.
There were 306 solver submissions including that interruption.

## Strict verdict

[335801](reviews/335801.log.txt) compared 423 observed tables with 424
references. [410 match exactly and 11 match after the registered
exclusions](comparison.tsv). The strict command exits 1 because of the
following three results. None was replaced in this round.

| Job | Test | Difference |
|---|---|---|
| 335448 | domain_coupled_contact | An incorrect encounter weight stops the run before contact.tsv |
| 335542 | domain_coupled_resume2 | 30 box segments have different history fields |
| 335558 | domain_coupled_resume_sphere | 22 sphere segments differ, including four trajectories |

[9it](../9it/README.md) isolates [#278](https://github.com/LifeWorks/GROOVE/issues/278)
and verifies the original tables on a separate revision.
[updates.tsv](updates.tsv) also lists the 11 changes already accepted
against the separate 9in references and the ten additional tables.
[Statistical intervals](statistics.tsv) give 198 passes out of 199.
The one retained plane failure belongs to #208. All 13 intervals
from the rigid control fall within their registered limits.

## Reconstruction

[335803](reviews/335803.log.txt) rebuilt the 1,026-file comparison
from [9ig/raw.zip](../9ig/raw.zip) and [delta.zip](delta.zip), then
replayed the interrupted launch and 420 reactive profiles. The final
status is 1 with the same three names. Choose an available queue before
repeating the review. The reviewer extracts all inputs from Git.

```bash
python3 -B rust/tools/round_review.py 9ir --check
python3 -B rust/tools/round_review.py 9ir --ledger
qsub -q "$QUEUE" -v REVISION=be3504ae4f22b90f60d65d523b28d4485154b4fb,STAGE=9ir,MODE=replay rust/pbs/regression_round.pbs
```
