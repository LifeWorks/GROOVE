# Distinguish two routes during MPI restart

[349136 and 349137](receipts.tsv) used `7f318bd4` with
driver `03556dd5`. All 48 first-step probes and controls have
measured distances within 0.001 nm of 1.005 for via or 1 for
direct. The [recount](summary.tsv) covers 432 segments and 1,824
frames. All 144 pairs of equivalent layouts match, including the
reactivated continuation after two edits. The 24 direct starts
convert at step one. The other 24 reach the same final product
at step two when activated and remain at the intermediate when
held. Tail checks include the prefix through step four when
reconstructing the route from the restored state. The 576
migrations include those induced by changes of partition.

```bash
python3 -B rust/reports/9qg/check.py | diff -u rust/reports/9qg/summary.tsv -
```
