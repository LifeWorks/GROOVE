# Release a converted point without resetting the state

[348043](348043.log.txt) on `f20dafb8` passed 35 plane tests.
The new [release case](../../tests/coupled/plane_rates.rs) uses
the 9nr upward seed 123 at D = 1. In both declaration orders the
P point binds at step two, stays bound through the edit to U,
then releases after changing the P off-rate. Its conversion total
remains one. Each cut is loaded both natively and from serial files.

[348047 and 348048](ci/receipts.tsv) used `0805511e`, which added
only the external experiment. The 870 serial and 758 functional
tests passed. Their coverage overlaps. See [9nu](../9nu/README.md)
for the C++ comparison, including late binding.
