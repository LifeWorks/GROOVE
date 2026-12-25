# Tenth common regression after maintenance

All [517 jobs](plan.tsv) on `7819e46c3574645f3af935060864472a6c8aa0a5` have the
planned exits. The [receipts](receipts.tsv) record 501 successes and
16 expected nonzero exits. PBS ran 197 on capybara, 64 on craven, 95 on
maggard and 161 on zeke. The [21 test counts](inventory/selected.tsv)
match, including 914 serial, 795 release and 66 spatial. These suites
overlap. The [P0–P11 ledger](priorities.tsv) has 226 assignments.

**The [strict review](reviews/353625.log.txt) and [Git replay](reviews/353702.log.txt)
returned 1.** Of [835 tables](comparison.tsv), 789 match exactly and 12
match after the original timing and placement exclusions. The remaining
34 changes affect [33 decisions](decisions.tsv). All 34 match the
[predeclared digest list](../9sb/replacements.tsv) from 352492.
The original comparisons remain in place.

* [9ru](../9ru/README.md) and [9rv](../9rv/README.md) reconstruct all
  1,540 affected rows in 29 trajectory tables. Of 15,206 retired
  encounters with an already bound partner, 6,056 crossed ranks.
  Poses, groups, assignments and states agree (#396).
* [9rd](../9rd/README.md) explains three changes to measured
  communication volume and two to PMPI calls (#396, #398). Two
  initial profile jobs still expected the previous calls. They are
  preserved alongside the [corrected driver](driver_corrections.tsv)
  at `e2789d39` which used the same solver (#401).
* The [next protocol](../9ra/protocol.md) pins these 34 reviewed
  changes explicitly and repeats the same exclusions.

## Interruptions

The [attempt ledger](attempts/issues.tsv) records 61 MPI interruptions
(#246), 26 timeouts (#247), two earlier profile checks (#401), two
launch failures (#403) and 20 system holds (#407). Keep all 111 apart
from the 517 completed cases, including [307 saved artifacts](interrupted.tsv).
Of [126 partial tables](prefixes.tsv), 120 are prefixes and three are
identical. The other three belong to the timing and placement run
349297. See [9rd](../9rd/README.md) for the matched operation counts.
All [24 review receipts](reviews/receipts.tsv) are available.

## Statistics and scaling

[275 of 276 intervals](statistics.tsv) pass. The 14 rows in 9nl reuse
the 9nj samples, giving 261 passes among 262 distinct comparisons.
349428 retains the #208 miss. [351969](../9qi/README.md) passes all
17 predeclared comparisons for the added competing routes.

The [rigid tests](rigid/summary.tsv) ran on n045 and n046 and
[reactive points](reactive/summary.tsv) on n048 and n049. All report
AMD EPYC 7662. Speedup compares four ranks with one at the same
threads per rank. Weak scaling doubles N relative to the four-rank
strong case. These are measured timings from this allocation.

| System | Threads per rank | Median ms | Speedup | Efficiency | Communication | Wait | Peak load | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 952.178 | 0.2989 | 7.47% | 83.813% | 82.799% | 1.2734 | 30.44% |
| 1,024 rigid | 2 | 163.953 | 1.1345 | 28.36% | 83.914% | 82.415% | 1.2734 | 27.62% |
| 2,048 points | 1 | 1,016.917 | 1.7909 | 44.77% | 48.057% | 47.620% | 1.0430 | 33.88% |
| 2,048 points | 2 | 1,938.802 | 0.7686 | 19.21% | 70.688% | 70.398% | 1.0430 | 21.95% |

Four-rank rigid single-thread measurements span 136.658 to 1,356.441 ms.
Keep the full timing range before making any throughput decision.
In [the correlated case](balance/summary.tsv), the mean peak divided by
ideal load falls from 4.0000 at fixed boundaries to 1.9961 with marginal
cuts and 1.0000 with conditional cuts. All three retain 270 associations
and 251 releases.

## Reproduce

Select Q using the live five-queue snapshot. Expect replay exit 1.

```bash
python3 -B rust/tools/round_review.py 9qa --check
python3 -B rust/tools/round_review.py 9qa --ledger
python3 -B rust/tools/round_priorities.py 9qa --check
python3 -B rust/pbs/round_replacements.py | diff -u rust/reports/9sb/replacements.tsv -
python3 -B rust/reports/9rz/check.py | diff -u rust/reports/9rz/summary.tsv -
qsub -q "$Q" -v REVISION=13c4df0bcc9fa7338141713d098d514f80b0a4be,STAGE=9qa,MODE=replay rust/pbs/regression_round.pbs
```
