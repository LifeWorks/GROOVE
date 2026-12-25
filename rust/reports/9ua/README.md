# Thirteenth campaign stopped at the feature audit

Solver `0bc23b82beb0c0b3503b929dc3890e03498441cf`. The original
[protocol](protocol.md) and [plan](plan.tsv) remain unchanged. The
delivery policy changed on December 25. Of 594 planned entries, all
538 submitted entries finished. The [56 unscheduled entries](preserve/not_run.tsv)
have no verdict. This is a partial result. The last complete common
comparison is [9ta](../9ta/README.md).

[365112](reviews/365112.log.txt) checked all 538 [outcomes](outcomes.tsv),
including 20 planned nonzero exits, and 850 [tables](tables.tsv). The
[decisions](decisions.tsv) show no unexpected outcomes. The [comparisons](comparison.tsv)
retain all original exceptions. The [interrupted attempt](interrupted.tsv)
is separate. See [statistics](statistics.tsv), [reactive](reactive/summary.tsv),
[rigid](rigid/summary.tsv) and [partitioning](balance/summary.tsv).
No earlier P11 decision was changed.

[365153](preserve/365153.log.txt) captured and verified 1,917 files, stored
as 1,500 unique payloads in [captured.zip](preserve/captured.zip). The
[archiver](../../pbs/partial_archive.pbs) uses the submitted ledger,
including each job log and each available manifest. The archive also
includes the four index tables from [pack.py](../9ga/pack.py).

Read one file from the repository root without the original PBS directories.

```sh
PYTHONPATH=rust/reports/9ga python3 -B -c 'from pathlib import Path; import pack; p=Path("rust/reports/9ua"); pack.show(p,p/"preserve/captured.zip","364529","summary.tsv")'
```

The audit stopped further automatic submissions. A future candidate
needs its own finite acceptance manifest. Preserve the historic
[reviews](reviews/receipts.tsv) including the earlier nonzero review.
