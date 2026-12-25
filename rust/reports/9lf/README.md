# Sixth common revision after maintenance

[408 PBS producers](receipts.tsv) ran solver
`ac9582b3aca4bbe04e06b0c8233dbac3249c355c`. All exit codes matched the
[predeclared plan](plan.tsv). There were 392 zero and 16 nonzero
exits, with no interrupted attempts. The [queue log](scheduling/decisions.tsv)
records load and eligible nodes at each launch. Jobs ran on craven
(179), maggard (45) and zeke (184).

[347368](reviews/347368.log.txt) and the [Git replay](reviews/347369.log.txt)
both found zero changes against the [frozen references](protocol.md).
Of the [593 comparisons](comparison.tsv), 576 match directly and 17
after the predeclared timing and placement exclusions. Retain the
[previous 20 changes](../9kq/README.md), including #319, #320, #322
and #325. The [initial replay](reviews/346869.log.txt) still reproduces
those differences with the earlier references.

## Acceptance stages

[78 assignments](priorities.tsv) connect P0–P11 to the actual job IDs,
solver, driver, exits and table names. The [decisions](decisions.tsv)
include 818 serial, 708 functional, 50 spatial, 12 rigid region, 27
mixed-body, five edit, 25 batch and four explicit plane tests. These
suites overlap. [#101](https://github.com/LifeWorks/GROOVE/issues/101)
remains open. Each result is limited to the models in that control.

| Stage | Selected PBS evidence | What was compared |
|---|---|---|
| P0–P4 | 346891, 346892, 346896, 346932, 346933, 347249, 347251, 347277, 347278 | Serial suites, threaded results, continued trajectories and consumers |
| P5–P6 | 346980, 346982, 347168, 347203, 347207 | Migration, original message peers and hybrid workers |
| P7 | 346958, 346979 | Sparse and idle exchanges and offline serial build |
| P8 | 346893, 346897 | Distributed geometry and rigid region tests |
| P9 | 346965, 346986, 346988, 347030, 347267 | Ownership, reversible reactions and catalytic template additions |
| P10 | 346901, 347015, 347028, 347051 | Conditional balance, output, sparse frames and restarts |
| P11 | 346890, 346910, 346998, 347211 | Paired intervals, strong and weak scaling and restart trials |

The [199 registered intervals](statistics.tsv) have 198 passes.
The planar study retains 27/28 in 346998 under #208. Reproducing that
outcome leaves it open. The later compartment and explicit membrane
studies use their own solvers and are outside the totals above.

## Two-node timings

Four-rank runs used n045 and n046. Strong speedup uses one process
with the same number of workers. Fractions below refer to the strong
case except for the last column. See [rigid](rigid/summary.tsv) and
[reactive](reactive/summary.tsv) for placement, load and measurement
ranges. In the two-thread reactive weak run the maximum was 1,530.008
ms and the median was 1,033.454 ms.

| System | Threads per rank | Strong ms | Speedup | Strong efficiency | Communication | Wait | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 131.371 | 2.1718 | 54.30% | 40.118% | 36.386% | 69.57% |
| 1,024 rigid | 2 | 107.866 | 1.7086 | 42.72% | 48.444% | 43.671% | 62.81% |
| 2,048 reactive | 1 | 707.720 | 2.5763 | 64.41% | 19.269% | 18.700% | 59.00% |
| 2,048 reactive | 2 | 605.368 | 2.4624 | 61.56% | 22.520% | 21.750% | 58.99% |

For the [clustered population](balance/summary.tsv) on four ranks,
hierarchical cuts reduced peak local population from 512 to 128 and
mean step time from 61.040 to 30.113 ms. Two threads per rank took
20.116 ms with the hierarchical cuts. Hardware and placement are
recorded alongside the raw timing series.

## Replaying from Git

The [base](../9ig/raw.zip) and [delta](delta.zip) cover 1,399 files
with 1,075 distinct payloads. Select an available queue first. The
replay uses the recorded jobs and performs no new trajectory draws.

```bash
python3 -B rust/tools/round_review.py 9lf --check
python3 -B rust/tools/round_review.py 9lf --ledger
python3 -B rust/tools/round_priorities.py 9lf --check
qsub -q "$Q" -v REVISION=a208941ba58ede67d9ca75e8b492fe49e8cfb278,STAGE=9lf,MODE=replay rust/pbs/regression_round.pbs
```
