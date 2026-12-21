# P10 first placement during the allocation scan

In `3248d46`, sample initial child positions before ID assignment.
Only parent ID, step, rule and seed affect these directions. If one
rank cannot place its child, the doubling scan propagates a single
failure byte in place of both counts. No owner commits the batch.
The tests repeat failures with one, three, five, eight and nine ranks,
including a lone failing parent at either end of the grid.

PBS 317367 at `47f5f66` counted the traffic logs of each old and new run
and verified the original result hashes. The [measurements](traffic.tsv)
sum per-rank calls and outgoing payloads on ordinary updates. No timings
or load-balancing traffic enter the comparison.

| Model | Before | After | Segments | Fewer rounds | Fewer messages | Fewer bytes |
|---|---:|---:|---:|---:|---:|---:|
| Independent | 317345 | 317357 | 210 | 9,816 | 11,376 | 182,016 |
| Births with binding | 317347 | 317358 | 198 | 15,796 | 18,294 | 292,704 |
| Removals with binding | 317339 | 317361 | 231 | 0 | 0 | 0 |

317357 reproduced the complete [9du table](../9du/population.tsv)
including the original counts. 317358 and 317361 reproduced the
[9dw birth](../9dw/birth.tsv) and [9dv removal](../9dv/death.tsv) tables.
317359 reproduced the [9dx samples](../9dx/metrics.tsv) and 32 intervals
on all three layouts. 317355 passed 620 serial checks, 317356 passed
21 partition tests and 93 MPI rows, and 317360 passed 531 overlapping
functional tests. See [commands](../../TESTING.md#population-exchange-counts).
