# Ninth common regression after maintenance

All [495 planned jobs](plan.tsv) on `c8784b2ac791112439c9d98d45d93a3d12d8a158`
finished with the expected exits. The [receipts](receipts.tsv)
record 479 successes and 16 expected nonzero results. The
[scheduling decisions](scheduling/decisions.tsv) assigned 172 to
capybara, 113 to craven, 46 to maggard and 164 to zeke. The
[P0–P11 index](priorities.tsv) has 184 assignments with overlap.
The serial, release, spatial, explicit plane and compartment selections
contain 892, 780, 59, 45 and 13 tests respectively.

**The complete review and Git replay each returned 1.**
[349236](reviews/349236.log.txt) and [349237](reviews/349237.log.txt)
agree on [all 784 tables](comparison.tsv). Of these, 767 matched
directly and 17 matched with the predeclared timing and placement
exclusions. The only changed [decision](decisions.tsv) is the
test count in 348678 for `9lh_directions`, 15 instead of 13.
[9pp](../9pp/README.md) identifies the two new transit tests and
retains the #394 discrepancy. Freeze the next selection only after
checking the serial test inventory of the new candidate.

## Interrupted work and scheduler records

[349072](attempts/349072.log.txt) timed out during the import
in `dual_after_distinct` under #247. [349085](queue.tsv) reused the
same solver and settings. [All four lines](prefixes.tsv) of the
interrupted table, including the header, match its replacement.
The [archived attempt](interrupted.zip) remains separate.

All 495 production receipts, both strict receipts and the interrupted
attempt are available. Of twelve intermediate reviews, the first
seven had passed the PBS history retention window when the review
ledger was refreshed. [Their dispatch times and logs](reviews/log_only.tsv)
use tracejob scheduler entries and the matching revision in each log.
The zero exit in these rows is the script's recorded status.
Scheduler start, completion and elapsed times are unavailable for
those seven. [The review receipts](reviews/receipts.tsv) contain
only records obtained from PBS. Refresh this ledger between batches.

## Statistical comparisons and performance

[258 of 259 intervals](statistics.tsv) pass. The 14 sensitivity rows
for 9nl reuse the 9nj regional samples. The total is 244 of 245
distinct comparisons. Job 348793 retains the #208 miss in normalized
planar displacement. The [new competition study](../9qi/README.md)
was run later on a separate revision.

[348660](rigid/summary.tsv) ran on [n048 and n049](rigid/hardware.txt)
and [348683](reactive/summary.tsv) on [n045 and n046](reactive/hardware.txt).
All four nodes report AMD EPYC 7662. Speedup compares four ranks with
one at equal threads per rank. Communication, wait and peak load refer
to the strong series. Weak scaling doubles N relative to the four-rank
strong case.

| System | Threads per rank | Median ms | Speedup | Efficiency | Communication | Wait | Peak load | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 133.248 | 2.1395 | 53.49% | 40.685% | 37.300% | 1.2734 | 68.87% |
| 1,024 rigid | 2 | 101.866 | 1.8108 | 45.27% | 46.979% | 42.408% | 1.2734 | 64.11% |
| 2,048 reactive | 1 | 715.053 | 2.5372 | 63.43% | 19.530% | 18.968% | 1.0430 | 59.20% |
| 2,048 reactive | 2 | 605.800 | 2.4528 | 61.32% | 22.563% | 21.863% | 1.0430 | 58.15% |

[348720](balance/summary.tsv) reduced the four-rank peak population
from 512 to 128 with conditional partitioning. Mean step time went
from 82.414 to 36.687 ms, or 27.039 ms with two workers per rank.

## Reproduction

The [base](../9ig/raw.zip) and [increment](delta.zip) recover 1,765
files with 1,372 distinct payloads. Select Q from the current queue
capacity and backlog. Expect the strict PBS comparison to return 1
for the count above.

```bash
python3 -B rust/tools/round_review.py 9pa --check
python3 -B rust/tools/round_review.py 9pa --ledger
python3 -B rust/tools/round_priorities.py 9pa --check
qsub -q "$Q" -v REVISION=5e3d31922cae18876d7c8485b7d4d9940bffdc62,STAGE=9pa,MODE=replay rust/pbs/regression_round.pbs
```
