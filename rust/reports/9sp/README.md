# Clock histories across two edits and parent-driven births

[355568](355568.log.txt) and [355576](355576.log.txt) passed all 32
segments at `31d8bb82` with probe `005277d8`. [Fixed](fixed.tsv) is
byte-identical to 355459. [Child](child.tsv) repeats the initial pause
in 355468, then places one child during the first interval and two in
the second. The live count and next ID both finish at 10. The only
change to that deck is the explicit 3.5 nm creation radius (#420).

Both recordings include a two-rank pause with two workers per rank
and three continuations at each edit. For each tracking choice, one
rank, four ranks and the relocated restart matched on poses, counts,
history and printed output. Enabling tracking on A and B preserved
the dynamics. See the [probe](../9so/protocol.md) for the independent
clock and lifetime checks. Empty shards occur in 4-rank runs.

Run `python3 -B rust/reports/9sp/check.py` to check saved evidence
including both original outcomes. Use the [queue](queue.tsv) to
reproduce either positive run on PBS.
