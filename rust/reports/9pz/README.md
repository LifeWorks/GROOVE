# Repeated plane conversions on deterministic engines

[348966](receipts.tsv) exercised all 36 [prescribed starts](protocol.md)
on `38b0d8aa` with `6ee87aa5`. [648 segments](multi_workers.tsv)
include 396 full-directory comparisons. All match. The 36 staged
returns through a hybrid cut agree with direct execution on the
native final save. The serial checkpoint reimport and direct run
agree with the independent [9px](../9px/README.md) reference for all
180 file digests covering copies, labels, trajectory, final positions
and RNG. This checks the local-contact, replicated MPI and Rayon
paths separately from [9py](../9py/README.md).

```bash
python3 -B rust/reports/9pz/check.py | diff -u rust/reports/9pz/summary.tsv -
```
