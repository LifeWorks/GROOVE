# A return to U across spatial domains

[348961 and 348963](receipts.tsv) used `38b0d8aa` and `6ee87aa5`.
All 24 first-step probes placed the second active site within 0.001 nm
of its 1.005 or 9 nm target. These distances are recorded with the
[stop](stop_placements.tsv) and [slow](slow_placements.tsv) cases.

The [recount](summary.tsv) verifies 216 segments and 912 frames.
All 24 activated trajectories leave U. The 12 nearer ones return at
step two. All held segments and the 12 remote activated trajectories
stay in the intermediate state. The 72 pairs of equivalent layouts
match across the saved output streams, including the changed grid
after the second edit. Step-five returns use the cumulative counts
from the direct trajectory. The 312 migrations include repartitioning.

```bash
python3 -B rust/reports/9py/check.py | diff -u rust/reports/9py/summary.tsv -
```
