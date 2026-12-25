# Distributed state reactions on existing rigid partners

The [9la protocol](../9la/protocol.md) starts from the same parent
and changes the number of ranks, grid, hierarchy and workers between
segments. In one branch E appears immediately. In the other, the new
forward switch runs with D for three steps before E appears. The
original A site is allowed to react even while its neighbor is bound.

[346821 and 346822](receipts.tsv), [346829 and 346830](review/receipts.tsv)
and [346840 and 346842](replay/receipts.tsv) cover the original,
first corrected and final corrected solvers. Their segment and cut
tables match exactly for each spelling. These seed-123 MPI cases
did not reproduce the serial seed-17 failure. Both spellings give the
same [128 segments](replay/compact/additions.tsv) and [448 saved
steps](replay/compact/cuts.tsv), apart from the expected changes in
writer and earlier rate identity. For each saved step the driver sums
the individual switch counters across the participating shards. It
checks those values against the free and coupled changes predicted
from the first-site history, independently of the output files.

Across all layouts there were six cross-rank associations and 17
migrations of linked bodies per spelling. Repeated segments contribute
to these totals. The [summary](summary.tsv) retains the run-specific
sequences. Recheck with `python3 -B rust/reports/9lb/check.py`.
