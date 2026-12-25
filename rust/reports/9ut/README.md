# Independent replay of the three changed worker tables

PBS 361730 used `5f830a3c` to reconstruct the [changes](changes.tsv)
from the 4,358 files in [9us](../9us/README.md). All 1,968 pairs of
worker rows agree except for 128 expected directory digests. The
serial ID changes and the same 1,856 unchanged files were verified
without reading the original PBS worker directories. Compare the
[queue](queue.tsv), [log](361730.log.txt) and [receipt](receipts.tsv).

```sh
cmp rust/reports/9us/changes.tsv rust/reports/9ut/changes.tsv
qsub -q "$Q" -v REVISION=5f830a3cf0face9a7c55159ea70f95089f089fcb,REPLAY=1 rust/pbs/worker_numbers.pbs
```
