# Communication changes between 9pa and 9qa

Use the four matched jobs in the [traffic driver](../../pbs/traffic_change.py)
and the 9qa partial review 349471. Check each solver, receipt, normalized
hash and row order. Drop only the clock and host columns named by the
regression. For reactions and shard output compare all remaining fields
except bytes. Rebuild each rank total from its 20 steps, keeping the
sign of each difference. Record the hashes of every original table.

For fresh rigid starts require exactly two more allgathers and two fewer
broadcasts per rank (#398). Require the same number of calls to each
family for restored cases. Compare both initial #401 attempts with the
corrected drivers, including the first rank's raw monitor output for
the interrupted balance sweep. Preserve the original strict verdicts.
A byte count alone does not identify the packets that changed.
