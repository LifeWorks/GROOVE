# Restoring the sampled plane-contact pose

Solver `060a58a9` translates sampled coordinates in the original
order and reuses the rod quaternion for the upright plane encounter.
[347664](receipts.tsv) repeated the six [9mr](../9mr/README.md)
starts. The initial encounter's restored coordinates agree exactly.
The maximum absolute difference after restoring the second pose is
8.105e-13 nm (rounded up). See [the six stages](summary.tsv).

[347665 and 347668](audit/receipts.tsv) replayed the 72 frozen starts
from [9mp](../9mp/README.md). All 144 incoming trajectories and both
return cuts match at file precision. All 1,224 intermediate RNG records
are identical. This resolves the 48 printed differences in trajectory
files under [#359](https://github.com/LifeWorks/GROOVE/issues/359).
The original and corrected [directed, serial and functional runs](ci/receipts.tsv)
have the same totals of 24, 859 and 747 passing checks.

The summary field for the second transition in this version of the
driver came from the old run. Use [9mt](../9mt/README.md) to confirm
each event independently. The file and RNG comparisons here use the
new output. Run [check.py](check.py) to verify the stored measurements.
