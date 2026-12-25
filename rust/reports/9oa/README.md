# Eighth common revision after maintenance

All [468 planned jobs](plan.tsv) at `8478e0bc92ed63c8eeab7893687a41dbd0fb3c45`
completed with the expected scheduler exits. [452 returned zero and
16 returned nonzero](receipts.tsv). The [scheduling records](scheduling/decisions.tsv)
cover 156 on capybara, 139 on craven, 12 on maggard and 161 on zeke.
The [P0–P11 index](priorities.tsv) lists 144 assignments including
jobs serving multiple stages. The overlapping selections include
870 serial, 758 functional, 35 explicit plane and 13 compartment tests.

**Both strict comparisons returned 1.** [348612](reviews/348612.log.txt)
and the independent [Git replay 348613](reviews/348613.log.txt) agree.
Of [712 tables](comparison.tsv), 694 matched directly and 17 matched
after the timing and placement exclusions in the [protocol](protocol.md).
Only `9lt_plane_multi` in 348480 changed. All 432 rows changed two
digest columns. The [five builds and per-file checks](../9ow/README.md)
trace both changes to [#359](https://github.com/LifeWorks/GROOVE/issues/359).
Keep the original decision and the new table separately.

Two additional [interrupted attempts](attempts/receipts.tsv), 348110
and 348134, used a wall observer tied to the earlier counter layout
([#383](https://github.com/LifeWorks/GROOVE/issues/383)).
[348155](driver_corrections.tsv) used the same solver and wall data
with the observer from `cde0d039`. All 102 records matched. The
[manifest](driver_corrections.tsv) identifies both earlier jobs and
the hashes of the two updated driver files. [Both logs](interrupted.zip)
remain available.

## Statistics and parallel performance

[258 of 259 intervals](statistics.tsv) passed. The two 14-row 9nj and
9nl comparisons use the same regional samples and different serial
references. There are 245 distinct endpoints, with 244 passing.
348204 retains the mixed free-particle planar MSD difference
([#208](../9fd/README.md)). Keep the independent follow-up separate.

Four ranks on [n048 and n049](rigid/hardware.txt) used AMD EPYC 7662
processors. Speedup is relative to one process at the same thread
count. Communication, wait and peak load refer to the strong series.
The one-thread [reactive](reactive/summary.tsv) strong series has a
5,401.927 ms maximum and a 703.121 ms median. Keep the delay visible
alongside [rigid](rigid/summary.tsv) timing.

| System | Threads per rank | Median ms | Speedup | Efficiency | Communication | Wait | Peak load | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 127.674 | 2.2223 | 55.56% | 39.026% | 35.109% | 1.2734 | 68.56% |
| 1,024 rigid | 2 | 100.443 | 1.8314 | 45.78% | 46.531% | 41.383% | 1.2734 | 65.17% |
| 2,048 reactive | 1 | 703.121 | 2.5797 | 64.49% | 61.656% | 61.385% | 1.0430 | 59.04% |
| 2,048 reactive | 2 | 589.829 | 2.5237 | 63.09% | 21.673% | 20.965% | 1.0430 | 59.68% |

[Conditional partitioning](balance/summary.tsv) reduced the four-rank
peak population from 512 to 128. Average step time dropped from 83.364
to 37.055 ms. Two workers per rank took 26.821 ms.

## Reproduction

The [base](../9ig/raw.zip) and [increment](delta.zip) recover
1,639 files with 1,276 distinct payloads. Choose a queue by current
capacity and backlog. Expect one strict difference in the final
PBS step. The local metadata checks should succeed.

```bash
python3 -B rust/tools/round_review.py 9oa --check
python3 -B rust/tools/round_review.py 9oa --ledger
python3 -B rust/tools/round_priorities.py 9oa --check
python3 -B rust/reports/9ow/check.py | diff -u rust/reports/9ow/summary.tsv -
qsub -q "$Q" -v REVISION=d415bd461f370833f760b10d31ce88d02d582194,STAGE=9oa,MODE=replay rust/pbs/regression_round.pbs
```
