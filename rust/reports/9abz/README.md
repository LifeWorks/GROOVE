# Independent accounting of candidate differences

[374477](374477.log.txt) used only the committed tables and artifacts
at `30f3c4791d120d21b363114ff4762dddc885d424` after capture 374460
and replay 374461. [The reviewer](../9va/account.py) preserved the
strict comparison and verified all [26 planned nonzero jobs](../9va/nonzero.tsv)
and the [nine failed attempts](../9va/attempts/issues.tsv). It generated
a [field-level explanation](../9va/differences.tsv) for each of 43 changed
tables from 35 producers, with the previous and observed digests checked
against the [unchanged comparison](../9va/updates.tsv).

The job also ran the individual replay tools for [schedules and order](../9abp/README.md),
[cut histories](../9abv/README.md), [owner decisions](../9abw/README.md),
[worker outputs](../9abx/README.md) and [history channels](../9aby/README.md).
The [remaining GUI clock](../9abr/README.md) was checked against both archived
tables and the expected change in representation. In 374421, 374423 and
374458 only the same five `live` counts differ. In 374425 exactly those
five cuts change once per origin (C++ and Rust) and label layout (9rq
and 9rw), so 20 of 1,024 history counts change. The original evidence
remains available for all 944 comparisons.

On a checkout containing the published summary, the [PBS script](../../pbs/review_candidate_tables.pbs)
also compares the generated table with the tracked copy. Run it at a
chosen revision using the instructions for [9va](../9va/README.md).
