# Merging contact regions after a proposed join

The [three-body input](../../tests/fixtures/sites/replay) places a
spectator outside the initial region of an associating pair. The new
dimer's envelope reaches that spectator. Start both regions again
from the original poses with the stream of their lowest ID. Only
the accepted proposal contributes to clocks, counts and events.

[335417](335417.log.txt) on `9ec7c40` passed five transport controls
and two serial-kernel comparisons. The new test requires two initial
regions, a single replay and equality of the full component records
and size transitions with one serial step from exactly those poses.

[335420](335420.log.txt) under Open MPI with driver `606be04`
matched [five segments](assemblies.tsv) with one and four ranks
and a hybrid two-rank checkpoint resumed on four ranks and one.
The [four-rank events](events-0.tsv) and the three adjacent files
show that steps 1 and 3 each repeat the proposal once. The sum
of eight rank-local replays represents two phases. Exactly one
cross-owner bond is counted on each of those steps and each
subsequent release occurs once. The full trajectory, event list,
CIF, counts, histogram, observable and transition digests agree.

See [queue](queue.tsv), [receipts](receipts.tsv) and
[scheduling](scheduling/decisions.tsv). Check from the repository root
with `python3 -B rust/reports/9ip/check.py`. The independent regions
in [9il](../9il/README.md) remain a separate distribution comparison.
